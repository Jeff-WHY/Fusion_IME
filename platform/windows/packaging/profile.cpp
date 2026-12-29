// Isolated VM only. No self-registration, profile activation or elevation.
#include "../tsf/ids.h"
#include <wrl/client.h>
#include <cstdio>
#include <string>
using Microsoft::WRL::ComPtr;
namespace {
constexpr GUID profile = {0x34658fcf,0x431b,0x4e33,{0x81,0xac,0x03,0xf2,0xba,0x9d,0x7f,0x11}};
constexpr LANGID lang = 0x0404; // zh-TW
constexpr wchar_t title[] = L"Fusion TSF (VM preview)";
constexpr wchar_t key[] = L"Software\\Classes\\CLSID\\{354BA2D1-83BC-4F91-B0D9-3BC3614F2617}";
constexpr wchar_t sub[] = L"InprocServer32";
struct Key {
    HKEY h = nullptr;
    ~Key() { if (h) RegCloseKey(h); }
};
HRESULT update(bool install, const std::wstring& path) {
    ComPtr<ITfInputProcessorProfiles> profiles;
    ComPtr<ITfCategoryMgr> categories;
    HRESULT hr = CoCreateInstance(CLSID_TF_InputProcessorProfiles,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&profiles));
    if (FAILED(hr)) return hr;
    hr = CoCreateInstance(CLSID_TF_CategoryMgr,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&categories));
    if (FAILED(hr)) return hr;
    Key root;
    DWORD disposition = 0;
    if (install) {
        if (GetFileAttributesW(path.c_str())==INVALID_FILE_ATTRIBUTES) return HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND);
        LSTATUS status = RegCreateKeyExW(HKEY_CURRENT_USER,key,0,nullptr,0,KEY_READ|KEY_WRITE,nullptr,&root.h,&disposition);
        if (status!=ERROR_SUCCESS) return HRESULT_FROM_WIN32(status);
        if (disposition!=REG_CREATED_NEW_KEY) return HRESULT_FROM_WIN32(ERROR_ALREADY_EXISTS);
        status = RegSetKeyValueW(root.h,sub,nullptr,REG_SZ,path.c_str(),DWORD((path.size()+1)*sizeof(wchar_t)));
        if (!status) status = RegSetKeyValueW(root.h,sub,L"ThreadingModel",REG_SZ,L"Apartment",sizeof(L"Apartment"));
        hr = HRESULT_FROM_WIN32(status);
        if (SUCCEEDED(hr)) hr = profiles->Register(service_id);
        bool registered = SUCCEEDED(hr);
        if (registered) hr = categories->RegisterCategory(service_id,GUID_TFCAT_TIP_KEYBOARD,service_id);
        bool categorized = SUCCEEDED(hr);
        if (categorized) hr = profiles->AddLanguageProfile(service_id,lang,profile,title,ARRAYSIZE(title)-1,
                                                          path.c_str(),ULONG(path.size()),0);
        if (SUCCEEDED(hr)) return S_OK;
        // If rollback fails, retain the exact path marker for diagnosis and retry.
        if (categorized && FAILED(categories->UnregisterCategory(service_id,GUID_TFCAT_TIP_KEYBOARD,service_id))) return hr;
        if (registered && FAILED(profiles->Unregister(service_id))) return hr;
    } else {
        LSTATUS status = RegOpenKeyExW(HKEY_CURRENT_USER,key,0,KEY_READ|KEY_WRITE,&root.h);
        if (status==ERROR_FILE_NOT_FOUND) return S_OK;
        if (status!=ERROR_SUCCESS) return HRESULT_FROM_WIN32(status);
        wchar_t existing[2048]; DWORD bytes = sizeof existing;
        status = RegGetValueW(root.h,sub,nullptr,RRF_RT_REG_SZ,nullptr,existing,&bytes);
        if (status || _wcsicmp(existing,path.c_str())) return E_ACCESSDENIED;
        hr = profiles->RemoveLanguageProfile(service_id,lang,profile);
        if (FAILED(hr)) return hr;
        hr = categories->UnregisterCategory(service_id,GUID_TFCAT_TIP_KEYBOARD,service_id);
        if (FAILED(hr)) return hr;
        hr = profiles->Unregister(service_id);
        if (FAILED(hr)) return hr;
    }
    LSTATUS status = RegDeleteKeyW(root.h,sub);
    if (status && status!=ERROR_FILE_NOT_FOUND) return HRESULT_FROM_WIN32(status);
    status = RegDeleteKeyW(HKEY_CURRENT_USER,key);
    return status ? HRESULT_FROM_WIN32(status) : hr;
}
}
int wmain(int argc, wchar_t** argv) {
    wchar_t file[2048]; DWORD n=GetModuleFileNameW(nullptr,file,ARRAYSIZE(file));
    if (!n || n>=ARRAYSIZE(file)) return 1;
    std::wstring path(file,n);
    path.resize(path.find_last_of(L'\\')+1);
    path += L"service.dll";
    wprintf(L"VM preview only: %ls\nHKCU\\%ls\nzh-TW: %ls\n",path.c_str(),key,title);
    if (argc==1) { puts("Dry run. No changes."); return 0; }
    if (argc!=3 || wcscmp(argv[2],L"--approved-disposable-vm")) return 2;
    bool install = !wcscmp(argv[1],L"install");
    if (!install && wcscmp(argv[1],L"remove")) return 2;
    if (FAILED(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED))) return 3;
    HRESULT hr=update(install,path);
    CoUninitialize();
    wprintf(L"HRESULT=0x%08lX\n",static_cast<unsigned long>(hr));
    return FAILED(hr) ? 4 : 0;
}
