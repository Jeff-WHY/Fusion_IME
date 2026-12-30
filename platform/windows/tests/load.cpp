#include "../tsf/ids.h"
#include <cstdio>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr,"failed line %d\n",__LINE__); return 1; } } while (0)

int wmain(int argc, wchar_t** argv) {
    CHECK(argc == 2);
    CHECK(SUCCEEDED(CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED)));
    auto dll = LoadLibraryExW(argv[1], nullptr, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    CHECK(dll);
    auto get = reinterpret_cast<decltype(&DllGetClassObject)>(GetProcAddress(dll,"DllGetClassObject"));
    auto unload = reinterpret_cast<decltype(&DllCanUnloadNow)>(GetProcAddress(dll,"DllCanUnloadNow"));
    CHECK(get && unload && unload() == S_OK);
    IClassFactory* factory = nullptr;
    CHECK(get(GUID_NULL,IID_PPV_ARGS(&factory)) == CLASS_E_CLASSNOTAVAILABLE);
    CHECK(get(service_id,IID_PPV_ARGS(&factory)) == S_OK && unload() == S_FALSE);
    CHECK(factory->LockServer(TRUE) == S_OK);
    ITfTextInputProcessor* tip = nullptr;
    CHECK(factory->CreateInstance(factory,IID_PPV_ARGS(&tip)) == CLASS_E_NOAGGREGATION);
    CHECK(factory->CreateInstance(nullptr,IID_PPV_ARGS(&tip)) == S_OK);
    ITfKeyEventSink* sink = nullptr;
    CHECK(tip->QueryInterface(IID_PPV_ARGS(&sink)) == S_OK);
    IUnknown* identity = nullptr;
    CHECK(sink->QueryInterface(IID_PPV_ARGS(&identity)) == S_OK && identity == tip);
    identity->Release();
    ITfTextInputProcessorEx* ex = nullptr;
    CHECK(tip->QueryInterface(IID_PPV_ARGS(&ex)) == S_OK);
    CHECK(ex->ActivateEx(nullptr,0,TF_TMAE_SECUREMODE) == E_ACCESSDENIED);
    CHECK(ex->ActivateEx(nullptr,0,TF_TMAE_CONSOLE) == E_ACCESSDENIED);
    CHECK(ex->ActivateEx(nullptr,0,0) == E_INVALIDARG);
    ex->Release();
    CHECK(tip->Activate(nullptr,0) == E_INVALIDARG);
    CHECK(tip->Deactivate() == S_OK);
    BOOL eaten = TRUE;
    CHECK(sink->OnTestKeyDown(nullptr,'A',0,&eaten) == S_OK && !eaten);
    eaten = TRUE;
    CHECK(sink->OnKeyDown(nullptr,'A',0,&eaten) == S_OK && !eaten);
    eaten = TRUE;
    CHECK(sink->OnTestKeyUp(nullptr,'A',0,&eaten) == S_OK && !eaten);
    eaten = TRUE;
    CHECK(sink->OnKeyUp(nullptr,'A',0,&eaten) == S_OK && !eaten);
    sink->Release();
    tip->Release();
    factory->Release();
    CHECK(unload() == S_FALSE);
    CHECK(get(service_id,IID_PPV_ARGS(&factory)) == S_OK);
    CHECK(factory->LockServer(FALSE) == S_OK);
    factory->Release();
    CHECK(unload() == S_OK);
    CHECK(FreeLibrary(dll));
    CoUninitialize();
}
