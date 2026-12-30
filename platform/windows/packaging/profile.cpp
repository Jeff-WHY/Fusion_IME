// Alpha1 engineering channel: offline file staging and recovery ONLY.
// No registration, activation, deletion by user-supplied path, or elevation.
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <shlobj.h>
#include <sddl.h>
#include <bcrypt.h>
#include <string>
#include <cstdio>
#include <vector>
#include <memory>
#include "payload.h"
#include "trust.h"
#include "plan.h"
#pragma comment(lib,"bcrypt.lib")
#pragma comment(lib,"advapi32.lib")
#pragma comment(lib,"shell32.lib")
#pragma comment(lib,"ole32.lib")
#pragma comment(lib,"uuid.lib")
using S=std::wstring;
struct File {
    HANDLE h=INVALID_HANDLE_VALUE;
    File()=default;
    File(const File&)=delete;
    ~File(){ if(h!=INVALID_HANDLE_VALUE) CloseHandle(h); }
    bool open(const S& path,bool dir,bool remove=false,bool create=false) {
        h=CreateFileW(path.c_str(),GENERIC_READ|(remove?DELETE:0)|(create?GENERIC_WRITE:0),
            dir?FILE_SHARE_READ|FILE_SHARE_WRITE:0,nullptr,create?CREATE_NEW:OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT|(dir?FILE_FLAG_BACKUP_SEMANTICS:0),nullptr);
        BY_HANDLE_FILE_INFORMATION i{};
        return h!=INVALID_HANDLE_VALUE && GetFileInformationByHandle(h,&i) &&
            !(i.dwFileAttributes&FILE_ATTRIBUTE_REPARSE_POINT) &&
            bool(i.dwFileAttributes&FILE_ATTRIBUTE_DIRECTORY)==dir && (dir || i.nNumberOfLinks==1);
    }
    bool erase() {
        FILE_DISPOSITION_INFO flag{TRUE};
        return SetFileInformationByHandle(h,FileDispositionInfo,&flag,sizeof flag)!=FALSE;
    }
    bool digest(const char* expected, std::vector<UCHAR>& bytes) {
        LARGE_INTEGER n{};
        if(!GetFileSizeEx(h,&n)||n.QuadPart<1||n.QuadPart>64*1024*1024) return false;
        bytes.resize(size_t(n.QuadPart)); DWORD read=0; UCHAR hash[32];
        if(!ReadFile(h,bytes.data(),DWORD(bytes.size()),&read,nullptr)||read!=bytes.size()||
           BCryptHash(BCRYPT_SHA256_ALG_HANDLE,nullptr,0,bytes.data(),read,hash,32)<0) return false;
        char hex[65]; for(int i=0;i<32;i++) sprintf_s(hex+2*i,65-2*i,"%02X",hash[i]);
        return strcmp(hex,expected)==0;
    }
};
static bool absent(const S& p) {
    return GetFileAttributesW(p.c_str())==INVALID_FILE_ATTRIBUTES && GetLastError()==ERROR_FILE_NOT_FOUND;
}
static bool secureDir(const S& p,const S& sid) {
    PSECURITY_DESCRIPTOR sd=nullptr;
    auto dacl=L"D:P(A;OICI;FA;;;"+sid+L")(A;OICI;FA;;;SY)";
    if(!ConvertStringSecurityDescriptorToSecurityDescriptorW(dacl.c_str(),SDDL_REVISION_1,&sd,nullptr)) return false;
    SECURITY_ATTRIBUTES sa{sizeof sa,sd,FALSE};
    bool ok=CreateDirectoryW(p.c_str(),&sa)!=FALSE;
    LocalFree(sd);return ok;
}
static bool noRegistration() {
    for(auto hive:{HKEY_CURRENT_USER,HKEY_LOCAL_MACHINE}) {
        for(auto id:{L"{2C9E427A-A3EA-4B5E-B0D9-3BC3614F2617}",L"{354BA2D1-83BC-4F91-B0D9-3BC3614F2617}"}) {
            for(auto path:{L"Software\\Classes\\CLSID\\",L"Software\\Microsoft\\CTF\\TIP\\"}) {
                HKEY k=nullptr; auto result=RegOpenKeyExW(hive,(S(path)+id).c_str(),0,KEY_READ|KEY_WOW64_64KEY,&k);
                if(k) RegCloseKey(k);
                if(result!=ERROR_FILE_NOT_FOUND) return false;
            }
        }
    }
    return true;
}
static int run(int argc,wchar_t** argv) {
    S op=argc>1?argv[1]:L"status";
    if(op==L"verify" && argc==2) {
        wchar_t module[2048]; DWORD len=GetModuleFileNameW(nullptr,module,2048);
        if(!len || len>=2048) return 10;
        S base(module,len); base.resize(base.find_last_of(L'\\')+1);
        bool trusted=true;
        for(auto& item:payload) {
            S path=base+item.name;
            File f; std::vector<UCHAR> bytes;
            if(!f.open(path,false)||!f.digest(item.sha,bytes)) return 10;
            if(!SetFilePointerEx(f.h,{},nullptr,FILE_BEGIN)) return 10;
            LONG result=verifyEmbedded(path.c_str(),f.h);
            wprintf(L"Authenticode %ls: 0x%08lX\n",item.name,static_cast<unsigned long>(result));
            if(result!=ERROR_SUCCESS) trusted=false;
        }
        if(!trusted) return 11;
        puts("Signature check only; registration disabled.");
        return 0;
    }
    bool stage=op==L"stage", repair=op==L"repair", clean=op==L"clean", remove=op==L"remove"||clean;
    if(!stage&&!repair&&!remove&&op!=L"status") return 2;
    bool apply=argc==3 && S(argv[2])==(clean?L"--confirm-clean-alpha1":L"--apply");
    if(argc>2&&!apply) return 2;
    HANDLE token=nullptr; DWORD n=0; BYTE buf[512]{}; TOKEN_ELEVATION elevation{};
    if(!OpenProcessToken(GetCurrentProcess(),TOKEN_QUERY,&token)) return 3;
    bool ok=GetTokenInformation(token,TokenElevation,&elevation,sizeof elevation,&n)&&
        GetTokenInformation(token,TokenUser,buf,sizeof buf,&n);
    CloseHandle(token);
    if(!ok) return 3;
#ifndef ALPHA_FIXTURE
    if(apply && elevation.TokenIsElevated) return 3;
#endif
    LPWSTR id=nullptr;
    if(!ConvertSidToStringSidW(reinterpret_cast<TOKEN_USER*>(buf)->User.Sid,&id)) return 3;
    S sid(id); LocalFree(id);
    PWSTR local=nullptr;
    if(FAILED(SHGetKnownFolderPath(FOLDERID_LocalAppData,KF_FLAG_DONT_VERIFY,nullptr,&local))) return 3;
    S base(local); CoTaskMemFree(local);
#ifdef ALPHA_FIXTURE
    wchar_t test[2048]; DWORD testlen=GetCurrentDirectoryW(2048,test);
    if(!testlen || testlen>=2048) return 3;
    base.assign(test,testlen);
    if(base.substr(base.find_last_of(L'\\')+1)!=L"alpha-test-only") return 3;
#endif
    if(base.size()<3||base[1]!=L':'||GetDriveTypeW(base.substr(0,3).c_str())!=DRIVE_FIXED) return 3;
    std::vector<std::unique_ptr<File>> guards;
    for(size_t pos=3;pos<=base.size();) {
        pos=base.find(L'\\',pos);
        auto g=std::make_unique<File>();
        if(!g->open(base.substr(0,pos),true)) return 3;
        guards.push_back(std::move(g));
        if(pos==S::npos) break;
        ++pos;
    }
    S root=base+L"\\FusionIME-Alpha", bin=root+L"\\Alpha1-" BUILD_ID;
    S journal=root+L"\\ownership-v1";
    S marker=L"Alpha1:file-only:v1:" BUILD_ID L":"+sid;
    DWORD bytes=DWORD(marker.size()*sizeof(wchar_t));
    wprintf(L"%ls: %ls\nFile-only Alpha1. No registration, no history or cache.\n%ls\n%ls\n",apply?L"Apply":L"Preview",op.c_str(),journal.c_str(),bin.c_str());
    for(auto& item:payload) wprintf(L"  %ls\n",item.name);
    if(!noRegistration()) { puts("Registration conflict or inaccessible inventory; no changes.");return 4; }
    bool fresh=absent(root);
    if(fresh && !(stage&&apply)) { puts("No staging root. No changes."); return repair?5:0; }
    if(fresh&&!secureDir(root,sid)) return 5;
    File guard;
    if(!guard.open(root,true,apply&&remove)) return 5;
    {
        File j;
        if(!j.open(journal,false,apply&&remove,fresh)) return 6;
        if(fresh) {
            DWORD written=0;
            if(!WriteFile(j.h,marker.data(),bytes,&written,nullptr)||written!=bytes||!FlushFileBuffers(j.h)) return 6;
        } else {
            S actual(marker.size()+1,L' '); DWORD got=0;
            if(!ReadFile(j.h,actual.data(),bytes+2,&got,nullptr)||got!=bytes||actual.compare(0,marker.size(),marker)!=0) return 6;
        }
        if(absent(bin)&&apply&&(stage||repair)&&!secureDir(bin,sid)) return 7;
        if(!absent(bin)) {
            File directory;
            if(!directory.open(bin,true,apply&&remove)) return 7;
            int pending=0;
            for(auto& item:payload) {
                S path=bin+L"\\"+item.name;
                std::vector<UCHAR> content;
                if(absent(path)) {
                    if(plan::reconcile(true,remove,plan::State::absent)==plan::Action::skip) continue;
                    if(!apply||!(stage||repair)) { ++pending;continue; }
                    wchar_t module[2048];DWORD len=GetModuleFileNameW(nullptr,module,2048);
                    if(!len||len>=2048) return 8;
                    S src(module,len);src.resize(src.find_last_of(L'\\')+1);src+=item.name;
                    File source, destination;
                    DWORD written=0;
                    if(!source.open(src,false)||!source.digest(item.sha,content)||!destination.open(path,false,false,true)||
                       !WriteFile(destination.h,content.data(),DWORD(content.size()),&written,nullptr)||written!=content.size()||
                       !FlushFileBuffers(destination.h)) {++pending;continue;}
                }
                File f;
                auto state=!f.open(path,false,apply&&remove)?plan::State::locked:
                    (f.digest(item.sha,content)?plan::State::owned:plan::State::unknown);
                auto action=plan::reconcile(true,remove,state);
                if(action==plan::Action::pending || action==plan::Action::refuse ||
                   (action==plan::Action::remove&&apply&&!f.erase())) {
                    wprintf(L"Pending, locked or unverified: %ls\n",item.name); ++pending;
                }
            }
            if(pending) return 8;
            if(remove&&apply&&!directory.erase()) return 9;
        }
        if(!remove || !apply) return 0;
        if(!absent(bin)||!j.erase()) return 9;
    }
    return guard.erase()?0:9;
}
int wmain(int argc,wchar_t** argv) {
    int rc=run(argc,argv);
    if(rc) wprintf(L"Blocked or pending (%d); do not force removal.\n",rc);
    return rc;
}
