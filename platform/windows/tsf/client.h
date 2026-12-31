#include <algorithm>
#pragma once
#include "../protocol/pipe.h"
#include <charconv>

namespace ipc {
struct Page {
    std::wstring preedit, commit, label;
    bool pass = false;
    LONG cursor = 0;
};
inline bool number(std::string_view s, uint64_t& result) {
    if (s.empty() || (s.size()>1 && s[0]=='0')) return false;
    auto r = std::from_chars(s.data(),s.data()+s.size(),result);
    return r.ec==std::errc{} && r.ptr==s.data()+s.size();
}
inline bool wide(std::string_view s, std::wstring& result) {
    if (s.empty()) { result.clear(); return true; }
    if (s.size()>1024) return false;
    result.resize(s.size());
    int n = MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,s.data(),int(s.size()),result.data(),int(result.size()));
    if (n<=0) return false;
    result.resize(n);
    return true;
}
inline std::vector<std::string_view> fields(std::string_view text) {
    std::vector<std::string_view> parts;
    for (;;) {
        auto i = text.find('\t');
        parts.push_back(text.substr(0,i));
        if (i==text.npos) return parts;
        text.remove_prefix(i+1);
    }
}
class Client {
    Handle pipe, process;
    std::string prefix, edit, snapshot;
    uint64_t request = 0;
    std::vector<char> buffer;
    bool exchange(const std::string& text, std::string& reply, Clock::time_point until) {
        if (!pipe || Clock::now()>=until || WaitForSingleObject(process.h,0)!=WAIT_TIMEOUT) return false;
        auto data = pack(text);
        DWORD n = 0;
        if (!WriteFile(pipe.h,data.data(),DWORD(data.size()),&n,nullptr) || n!=data.size()) return false;
        buffer.resize(65540);
        while (Clock::now()<until) {
            if (ReadFile(pipe.h,buffer.data(),DWORD(buffer.size()),&n,nullptr)) {
                if (!wire::valid({buffer.data(),n}) || Clock::now()>=until) return false;
                reply.assign(buffer.data()+4,n-4);
                return true;
            }
            if (GetLastError()!=ERROR_NO_DATA) return false;
            SwitchToThread();
        }
        return false;
    }
    std::string tag() { return prefix+std::to_string(++request)+"\t1"; }
public:
    uint64_t shiftMask=0;
    bool allowTab=false;
    size_t predictions = 0;
    std::wstring menu;
    bool connected() const { return bool(pipe); }
    void close() { allowTab=false; shiftMask=0; predictions=0; menu.clear(); snapshot.clear(); pipe.reset(); process.reset(); edit.clear(); prefix.clear(); request=0; }
    bool begin(Clock::time_point until) {
        close();
        Identity me;
        if (!image(GetCurrentProcess(),hostPath()) || !me.read(GetCurrentProcess())) return false;
        pipe.h = CreateFileW(me.name().c_str(),FILE_READ_DATA|FILE_WRITE_DATA|FILE_READ_ATTRIBUTES|FILE_WRITE_ATTRIBUTES|SYNCHRONIZE,
            0,nullptr,OPEN_EXISTING,SECURITY_SQOS_PRESENT|SECURITY_IDENTIFICATION,nullptr);
        DWORD mode = PIPE_READMODE_MESSAGE|PIPE_NOWAIT;
        if (!pipe || !SetNamedPipeHandleState(pipe.h,&mode,nullptr,nullptr) || !peer(pipe.h,false,me,process)) { close(); return false; }
        std::string reply;
        if (!exchange("Hello\t1\t1\t0\tshift-v2",reply,until)) { close(); return false; }
        auto f = fields(reply);
        uint64_t gen;
        if (f.size()!=7 || reply.rfind("Ready\t1\t1\t0\tshift-v2\t",0)!=0 || !number(f[5],gen) || !gen || f[6]!="1") { close(); return false; }
        auto epoch = std::to_string(Clock::now().time_since_epoch().count());
        prefix = "1\t"+std::to_string(gen)+"\t"+epoch+"\t"+epoch+"\t";
        auto id = tag();
        if (!exchange("Focus\t"+id,reply,until) || reply!="Ok\t"+id) { close(); return false; }
        return true;
    }
    bool key(const std::string& token, Page& page, Clock::time_point until) {
        if (!edit.empty()) return false;
        auto id = tag();
        std::string reply;
        std::string msg="Key\t"+id+"\t"+token;
        if (token.size()==2 && (token[0]=='P' || token[0]=='T')) {
            if (snapshot.empty() || token[1]<'1' || size_t(token[1]-'0')>predictions) return false;
            bool tab=token[0]=='T';
            if (tab ? (!allowTab || token[1]!='1') : !(shiftMask & (1u<<(token[1]-'1')))) return false;
            msg="Predict\t"+id+"\t"+snapshot+(tab?"\tTab\t":"\tShift\t")+token[1];
        }
        if (!exchange(msg,reply,until) || reply.rfind("Frame\t"+id+"\t",0)!=0) return false;
        auto f = fields(reply);
        if (f.empty() || (f.back()!="EN" && f.back()!="ZH")) return false;
        bool english = f.back()=="EN";
        f.pop_back();
        uint64_t cursor, total, start, active;
        if (f.size()<16 || f.size()>26 || f.size()%2 || (f[7]!="handled" && f[7]!="pass") ||
            f[13]!=f[5] || f[14]!=f[5] || !number(f[9],cursor) || !number(f[10],total) ||
            !number(f[11],start) || !number(f[12],active) || start>total || start%5 ||
            (total ? active>=total || active/5!=start/5 : active!=0) ||
            (f.size()-16)/2!=std::min<uint64_t>(5,total-start)) return false;
        Page next;
        if (!wide(f[8],next.preedit) || !wide(f[15],next.commit) || cursor>next.preedit.size() ||
            (!next.commit.empty() && !next.preedit.empty())) return false;
        if (cursor<next.preedit.size() && IS_LOW_SURROGATE(next.preedit[size_t(cursor)])) return false;
        next.cursor = LONG(cursor);
        next.label = english ? L"EN" : L"\u4e2d";
        next.pass = f[7]=="pass";
        for (size_t i=16;i<f.size();i+=2) {
            std::wstring text;
            auto slot = (i-16)/2;
            if (f[i]!=std::to_string(slot+1) || !wide(f[i+1],text) || text.empty()) return false;
            next.label += (active==start+slot ? L"  >" : L"   ")+std::to_wstring(slot+1)+L". "+text;
        }
        edit = f[14];
        page = std::move(next);
        return true;
    }
    bool finish(bool applied, Clock::time_point until) {
        if (edit.empty()) return false;
        auto id = tag();
        std::string reply;
        bool ok = exchange((applied?"Applied\t":"Aborted\t")+id+"\t"+edit,reply,until);
        allowTab=false; shiftMask=0; predictions=0; menu.clear(); snapshot.clear();
        if (ok && reply!="Ok\t"+id) {
            auto f=fields(reply);
            uint64_t version=0;
            ok=applied && reply.rfind("Ok\t"+id+"\tPrediction\t"+edit+"\t",0)==0 &&
                f.size()>=13 && f.size()<=17 && number(f[9],version) && version &&
                (f[10]=="0" || f[10]=="1") && number(f[11],shiftMask) && shiftMask<(1u<<(f.size()-12));
            if (ok) {
                allowTab=f[10]=="1";
                snapshot=edit+"\t"+std::string(f[9]);
            }
            for (size_t i=12;ok && i<f.size();++i) {
                std::wstring word;
                ok=wide(f[i],word) && !word.empty();
                menu+=L"  ";
                bool numeric=shiftMask & (1u<<predictions);
                if (!predictions && allowTab) menu+=numeric?L"Tab/":L"Tab: ";
                if (numeric) menu+=L"Shift+"+std::to_wstring(predictions+1)+L": ";
                menu+=word;
                ++predictions;
            }
        }
        edit.clear();
        if (!ok || !applied) close();
        return ok;
    }
};
}
