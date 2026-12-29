#include "ids.h"
#include <atomic>
#include <new>

namespace {
std::atomic<long> objects{0}, locks{0};

// CRTP keeps deletion on the concrete type without changing COM vtables.
template<class T, class Interface>
class Object : public Interface {
    std::atomic<ULONG> refs{1};
protected:
    Object() { ++objects; }
    ~Object() { --objects; }
public:
    ULONG STDMETHODCALLTYPE AddRef() override { return ++refs; }
    ULONG STDMETHODCALLTYPE Release() override {
        const ULONG left = --refs;
        if (!left) delete static_cast<T*>(this);
        return left;
    }
};

class Service final : public Object<Service, ITfTextInputProcessor>, public ITfKeyEventSink {
    ITfKeystrokeMgr* keys = nullptr;
    TfClientId client = 0;
    bool changing = false;
    static HRESULT pass(BOOL* eaten) {
        if (!eaten) return E_POINTER;
        *eaten = FALSE;
        return S_OK;
    }
public:
    ULONG STDMETHODCALLTYPE AddRef() override { return Object::AddRef(); }
    ULONG STDMETHODCALLTYPE Release() override { return Object::Release(); }
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid == IID_IUnknown || iid == __uuidof(ITfTextInputProcessor))
            *out = static_cast<ITfTextInputProcessor*>(this);
        else if (iid == __uuidof(ITfKeyEventSink))
            *out = static_cast<ITfKeyEventSink*>(this);
        else return E_NOINTERFACE;
        AddRef();
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE Activate(ITfThreadMgr* mgr, TfClientId id) override {
        if (!mgr || id == 0) return E_INVALIDARG;
        if (keys || changing) return E_UNEXPECTED;
        changing = true;
        ITfKeystrokeMgr* k = nullptr;
        HRESULT hr = mgr->QueryInterface(IID_PPV_ARGS(&k));
        if (SUCCEEDED(hr)) {
            hr = k->AdviseKeyEventSink(id, this, TRUE);
            if (hr == S_OK) { keys = k; client = id; }
            else k->Release();
        }
        changing = false;
        return hr;
    }
    HRESULT STDMETHODCALLTYPE Deactivate() override {
        if (changing) return E_UNEXPECTED;
        if (!keys) return S_OK;
        changing = true;
        AddRef();
        const HRESULT hr = keys->UnadviseKeyEventSink(client);
        keys->Release();
        keys = nullptr;
        client = 0;
        changing = false;
        Release();
        return hr;
    }
    HRESULT STDMETHODCALLTYPE OnSetFocus(BOOL) override { return S_OK; }
    HRESULT STDMETHODCALLTYPE OnTestKeyDown(ITfContext*, WPARAM, LPARAM, BOOL* e) override { return pass(e); }
    HRESULT STDMETHODCALLTYPE OnTestKeyUp(ITfContext*, WPARAM, LPARAM, BOOL* e) override { return pass(e); }
    HRESULT STDMETHODCALLTYPE OnKeyDown(ITfContext*, WPARAM, LPARAM, BOOL* e) override { return pass(e); }
    HRESULT STDMETHODCALLTYPE OnKeyUp(ITfContext*, WPARAM, LPARAM, BOOL* e) override { return pass(e); }
    HRESULT STDMETHODCALLTYPE OnPreservedKey(ITfContext*, REFGUID, BOOL* e) override { return pass(e); }
};

class Factory final : public Object<Factory, IClassFactory> {
public:
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid != IID_IUnknown && iid != IID_IClassFactory) return E_NOINTERFACE;
        *out = static_cast<IClassFactory*>(this);
        AddRef();
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown* outer, REFIID iid, void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (outer) return CLASS_E_NOAGGREGATION;
        auto* obj = new(std::nothrow) Service;
        if (!obj) return E_OUTOFMEMORY;
        HRESULT hr = obj->QueryInterface(iid,out);
        obj->Release();
        return hr;
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) override {
        if (lock) { ++locks; return S_OK; }
        long count = locks.load();
        while (count > 0) {
            if (locks.compare_exchange_weak(count, count-1)) return S_OK;
        }
        return E_UNEXPECTED;
    }
};
}

extern "C" __declspec(dllexport) HRESULT STDAPICALLTYPE DllCanUnloadNow() {
    return !objects.load() && !locks.load() ? S_OK : S_FALSE;
}
extern "C" __declspec(dllexport) HRESULT STDAPICALLTYPE DllGetClassObject(REFCLSID id, REFIID iid, void** out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (id != service_id) return CLASS_E_CLASSNOTAVAILABLE;
    auto* f = new(std::nothrow) Factory;
    if (!f) return E_OUTOFMEMORY;
    HRESULT hr = f->QueryInterface(iid,out);
    f->Release();
    return hr;
}
