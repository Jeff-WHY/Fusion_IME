#pragma once
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <sddl.h>
#include <string>
#include <vector>
#include <chrono>
#include "frame.h"

namespace ipc {
#ifdef FUSION_TYPING_LAB
inline constexpr bool lab = true;
#elif defined(FUSION_ENGINE_SERVER)
inline bool lab = false;
#else
inline constexpr bool lab = false;
#endif
using Clock = std::chrono::steady_clock;
using namespace std::chrono_literals;
struct Handle {
    HANDLE h = nullptr;
    Handle() = default;
    Handle(const Handle&) = delete;
    Handle& operator=(const Handle&) = delete;
    ~Handle() { reset(); }
    void reset() { if (*this) CloseHandle(h); h = nullptr; }
    explicit operator bool() const { return h && h != INVALID_HANDLE_VALUE; }
};

// A logon SID, not the account SID, scopes the DACL to one logon.
struct Identity {
    DWORD session = 0, integrity = 0;
    std::wstring logon;
    bool read(HANDLE process) {
        Handle token;
        if (!OpenProcessToken(process, TOKEN_QUERY, &token.h)) return false;
        DWORD n, app = 1;
        if (!GetTokenInformation(token.h,TokenIsAppContainer,&app,sizeof app,&n) || app ||
            !GetTokenInformation(token.h,TokenSessionId,&session,sizeof session,&n)) return false;
        alignas(TOKEN_GROUPS) BYTE buf[512];
        if (!GetTokenInformation(token.h,TokenIntegrityLevel,buf,sizeof buf,&n)) return false;
        auto sid = reinterpret_cast<TOKEN_MANDATORY_LABEL*>(buf)->Label.Sid;
        integrity = *GetSidSubAuthority(sid,*GetSidSubAuthorityCount(sid)-1);
#ifndef FUSION_PIPE_TEST
        if (!session || integrity != SECURITY_MANDATORY_MEDIUM_RID || IsTokenRestricted(token.h)) return false;
#endif
        if (!GetTokenInformation(token.h,TokenLogonSid,buf,sizeof buf,&n)) return false;
        auto groups = reinterpret_cast<TOKEN_GROUPS*>(buf);
        LPWSTR value = nullptr;
        if (groups->GroupCount != 1 || !ConvertSidToStringSidW(groups->Groups[0].Sid,&value)) return false;
        logon = value;
        LocalFree(value);
        return true;
    }
    std::wstring name() const {
        if (lab) return L"\\\\.\\pipe\\Fusion.Alpha.TypingLab.v1." + logon;
#ifdef FUSION_PIPE_TEST
        return L"\\\\.\\pipe\\Fusion.Alpha.CI.v2." + logon;
#else
        return L"\\\\.\\pipe\\Fusion.Alpha.TSF.v2." + logon;
#endif
    }
};
inline std::wstring sibling(const wchar_t* file) {
    HMODULE module = nullptr;
    static const int anchor = 0;
    if (!GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        reinterpret_cast<LPCWSTR>(&anchor),&module)) return {};
    wchar_t path[2048];
    DWORD n = GetModuleFileNameW(module,path,2048);
    if (!n || n >= 2048) return {};
    auto slash = wcsrchr(path,L'\\');
    return slash ? std::wstring(path,slash+1) + file : std::wstring();
}
inline std::wstring hostPath() {
    if (lab) return sibling(L"TypingLab.exe");
#ifdef FUSION_PIPE_TEST
    return sibling(L"pipe_test.exe");
#else
    wchar_t path[MAX_PATH];
    UINT n = GetSystemDirectoryW(path,MAX_PATH);
    if (!n || n >= MAX_PATH) return {};
    return std::wstring(path) + L"\\notepad.exe";
#endif
}
inline bool image(HANDLE p, const std::wstring& wanted) {
    wchar_t path[2048]; DWORD n = 2048;
    return !wanted.empty() && QueryFullProcessImageNameW(p,0,path,&n) && !_wcsicmp(path,wanted.c_str());
}
inline bool peer(HANDLE pipe, bool server, const Identity& me, Handle& process) {
    ULONG pid = 0;
    if (!(server ? GetNamedPipeClientProcessId(pipe,&pid) : GetNamedPipeServerProcessId(pipe,&pid))) return false;
    process.h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE,FALSE,pid);
    Identity other;
    return process && other.read(process.h) && other.logon == me.logon && other.session == me.session &&
        other.integrity == me.integrity && image(process.h,server ? hostPath() : sibling(L"engine.exe")) &&
        WaitForSingleObject(process.h,0) == WAIT_TIMEOUT;
}
inline std::string pack(const std::string& text) {
    std::string data(4,'\0');
    for (unsigned i=0;i<4;++i) data[i] = char((text.size() >> (8*i)) & 255);
    return data+text;
}
}
