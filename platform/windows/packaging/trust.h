#pragma once
#include <wintrust.h>
#include <softpub.h>
#pragma comment(lib,"wintrust.lib")

// Offline negative gate, not publisher authorization. Never import certificates.
static LONG verifyEmbedded(const wchar_t* path, HANDLE file) {
    WINTRUST_FILE_INFO info{};
    info.cbStruct=sizeof info;
    info.pcwszFilePath=path;
    info.hFile=file;
    WINTRUST_DATA data{};
    data.cbStruct=sizeof data;
    data.dwUIChoice=WTD_UI_NONE;
    data.fdwRevocationChecks=WTD_REVOKE_WHOLECHAIN;
    data.dwProvFlags=WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT;
    data.dwUnionChoice=WTD_CHOICE_FILE;
    data.pFile=&info;
    data.dwStateAction=WTD_STATEACTION_VERIFY;
    GUID policy=WINTRUST_ACTION_GENERIC_VERIFY_V2;
    LONG status=WinVerifyTrust(reinterpret_cast<HWND>(INVALID_HANDLE_VALUE),&policy,&data);
    data.dwStateAction=WTD_STATEACTION_CLOSE;
    WinVerifyTrust(reinterpret_cast<HWND>(INVALID_HANDLE_VALUE),&policy,&data);
    return status;
}
