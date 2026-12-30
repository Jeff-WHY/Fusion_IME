#include "client.h"
#include "ids.h"
#include <atomic>
#include <new>
#include <cctype>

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

}
#include "edit.h"
namespace {
class Service final : public Object<Service, ITfTextInputProcessorEx>, public ITfKeyEventSink,
                      public ITfCompositionSink, public ITfThreadMgrEventSink, public ITfTextEditSink {
#ifdef FUSION_TYPING_LAB
public:
    const wchar_t* stage=L"Waiting";
private:
#define LAB_STAGE(s) stage = L##s
#else
#define LAB_STAGE(s) ((void)0)
#endif
    ComPtr<ITfSource> watched;
    ComPtr<ITfRange> anchor;
    DWORD watchCookie=TF_INVALID_COOKIE;
    void unwatch() {
        anchor.Reset();
        auto old=watched;
        watched.Reset();
        if (old) old->UnadviseSink(watchCookie);
        watchCookie=TF_INVALID_COOKIE;
    }
    bool watch(ITfContext* ctx, ITfRange* pos) {
        ComPtr<ITfSource> src;
        if (!pos || ctx->QueryInterface(IID_PPV_ARGS(&src))!=S_OK ||
            src->AdviseSink(__uuidof(ITfTextEditSink),static_cast<ITfTextEditSink*>(this),&watchCookie)!=S_OK) return false;
        watched=src; anchor=pos; doc.owner=ctx;
        return true;
    }
    ComPtr<ITfThreadMgr> manager;
    ComPtr<ITfSource> source;
    DWORD cookie = TF_INVALID_COOKIE;
    Document doc;
    ipc::Client channel;
    ::keys::ShiftTap shift;
    Clock::time_point retry{};
    static unsigned side(WPARAM vk, LPARAM flags) {
        if (vk==VK_LSHIFT || vk==VK_RSHIFT) return UINT(vk);
        return vk==VK_SHIFT ? MapVirtualKeyW((flags>>16)&255,MAPVK_VSC_TO_VK_EX) : 0;
    }
    static bool shortcut() {
        for (int k : {VK_CONTROL,VK_MENU,VK_LWIN,VK_RWIN}) if (GetKeyState(k)<0) return true;
        return false;
    }
    bool busy = false;
    bool invalidated = false;
    void invalidate() noexcept {
        shift.cancel();
        ++doc.epoch;
        invalidated = true;
        if (busy) return;
        busy = true;
        channel.close();
        unwatch();
        doc.abandon(client);
        busy = false;
        invalidated = false;
    }
    bool focused(ITfContext* ctx) const {
        if (!manager || !ctx || invalidated || changing) return false;
        ComPtr<ITfThreadMgrEx> ex;
        DWORD flags = 0;
        if (manager.As(&ex)!=S_OK || ex->GetActiveFlags(&flags)!=S_OK ||
            (flags & (TF_TMF_UIELEMENTENABLEDONLY | TF_TMF_SECUREMODE))) return false;
        ComPtr<ITfDocumentMgr> focus;
        ComPtr<ITfContext> top;
        BOOL active = FALSE;
        return manager->IsThreadFocus(&active)==S_OK && active && manager->GetFocus(&focus)==S_OK &&
            focus && focus->GetTop(&top)==S_OK && top.Get()==ctx && (!doc.owner || doc.owner.Get()==ctx);
    }
    std::string eligible(ITfContext* ctx,WPARAM vk,LPARAM flags) const {
        if (!keys || !ctx || busy || changing || !ipc::image(GetCurrentProcess(),ipc::hostPath())) return {};
        if (doc.owner && doc.owner.Get()!=ctx) return {};
        if (Clock::now()<retry) return {};
        if (anchor && doc.popup && IsWindowVisible(doc.popup) && channel.predictions && !(flags&(1L<<30)) &&
            GetKeyState(VK_CONTROL)>=0 && GetKeyState(VK_SHIFT)>=0 && GetKeyState(VK_LWIN)>=0 && GetKeyState(VK_RWIN)>=0) {
            if (vk==VK_TAB && GetKeyState(VK_MENU)>=0) return "P1";
            if (GetKeyState(VK_MENU)<0 && GetKeyState(VK_RMENU)>=0 && vk>='1' && vk<='5' && vk-'0'<=channel.predictions)
                return std::string("P")+char(vk);
        }
        if (shortcut()) return {};
        bool modified = GetKeyState(VK_SHIFT)<0;
        if (vk>255 || (vk>='A' && vk<='Z' && MapVirtualKeyW(UINT(vk),MAPVK_VK_TO_CHAR)!=vk)) return {};
        if (vk>='A' && vk<='Z') return std::string(1,char(vk+((modified!=bool(GetKeyState(VK_CAPITAL)&1))?0:32)));
        if (doc.composition && modified && vk==VK_OEM_MINUS && MapVirtualKeyW(UINT(vk),MAPVK_VK_TO_CHAR)=='-') return "_";
        if (doc.composition && !modified && (vk=='0' || (vk>='6' && vk<='9'))) return std::string(1,char(vk));
        if (doc.composition && !modified && vk>=VK_OEM_1 && vk<=VK_OEM_8) {
            UINT symbol=MapVirtualKeyW(UINT(vk),MAPVK_VK_TO_CHAR);
            if (symbol>=33 && symbol<127 && std::ispunct(int(symbol))) return std::string(1,char(symbol));
        }
        return ::keys::token(UINT(vk),bool(doc.composition),modified,(flags&(1L<<30))!=0);
    }
    bool handle(ITfContext* ctx,const std::string& token,BOOL* eaten) {
        using namespace std::chrono_literals;
        auto until = Clock::now()+50ms;
        ::keys::Attempt attempt{doc.epoch};
        ComPtr<ITfRange> before,after;
        bool predict=token.size()==2 && token[0]=='P';
        if (predict && !anchor) return false;
        auto valid = [&]{ return focused(ctx) && doc.epoch==attempt.epoch && Clock::now()<until; };
        LAB_STAGE("Focus / read session denied");
        if (!valid() || !SyncEdit::run(ctx,client,TF_ES_READ,[&](TfEditCookie ec) -> HRESULT {
            LAB_STAGE("Selection / input scope denied");
            if (!caret(ctx,ec,before) || (anchor && !samePoint(ec,before.Get(),anchor.Get()))) return E_FAIL;
            ComPtr<ITfRange> r;
            return (!doc.composition || doc.matches(ec,before.Get(),r)) ? S_OK : E_FAIL;
        }) || !valid()) return false;
        LAB_STAGE("Lab engine unavailable");
        if (!channel.connected() && (doc.composition || !channel.begin(until))) {
            retry=Clock::now()+250ms; return false;
        }
        unwatch();
        doc.hide();
        ipc::Page page;
        LAB_STAGE("Engine query rejected");
        if (!valid() || !channel.key(token,page,until) || !valid()) return false;
        if (page.pass && (!doc.composition || page.commit.empty() || !page.preedit.empty())) return false;
        RECT rect{};
        if (token=="Shift" && !doc.composition) {
            if (!page.commit.empty() || !page.preedit.empty() || !channel.finish(true,until)) return false;
            channel.close();
            if (valid()) doc.show(page.label,rect);
            return true;
        }
        LAB_STAGE("Write session denied");
        bool applied = SyncEdit::run(ctx,client,TF_ES_READWRITE,[&](TfEditCookie ec) -> HRESULT {
            LAB_STAGE("Write selection changed");
            ComPtr<ITfRange> selection,range;
            if (!valid() || !caret(ctx,ec,selection) || !samePoint(ec,selection.Get(),before.Get())) return E_FAIL;
            LAB_STAGE("Composition mismatch or start denied");
            if (predict) {
                if (doc.composition || page.commit.empty() || !page.preedit.empty()) return E_FAIL;
                range=selection;
            } else if (doc.composition) {
                if (!doc.matches(ec,selection.Get(),range)) return E_FAIL;
            } else {
                ComPtr<ITfContextComposition> api;
                if (page.preedit.empty() || ctx->QueryInterface(IID_PPV_ARGS(&api))!=S_OK) return E_FAIL;
                ComPtr<ITfComposition> created;
                if (!valid() || api->StartComposition(ec,selection.Get(),this,&created)!=S_OK || !created) return E_FAIL;
                doc.owner = ctx; doc.composition = created;
                if (created->GetRange(&range)!=S_OK || !range) return E_FAIL;
                BOOL empty = FALSE;
                if (range->IsEmpty(ec,&empty)!=S_OK || !empty || !samePoint(ec,selection.Get(),range.Get())) return E_FAIL;
            }
            const auto& text = page.preedit.empty() ? page.commit : page.preedit;
            if (!valid() || !attempt.claim(doc.epoch,true,Clock::now()<until)) return E_FAIL;
            *eaten = TRUE;
            HRESULT written=range->SetText(ec,0,text.data(),LONG(text.size()));
            if (written!=S_OK) {
                if (written==TF_E_NOLOCK || written==TS_E_READONLY) *eaten=FALSE;
                return E_FAIL;
            }
            if (!valid()) return E_FAIL;
            doc.previous = text;
            doc.previousCursor=page.cursor;
            LONG delta=page.preedit.empty()?0:page.cursor-LONG(text.size()), moved=0;
            if (delta && (range->ShiftEnd(ec,delta,&moved,nullptr)!=S_OK || moved!=delta)) return E_FAIL;
            if (range->Collapse(ec,TF_ANCHOR_END)!=S_OK) return E_FAIL;
            TF_SELECTION next{range.Get(),{TF_AE_NONE,FALSE}};
            if (!valid() || ctx->SetSelection(ec,1,&next)!=S_OK || !valid()) return E_FAIL;
            if (page.preedit.empty()) {
                HRESULT hr=predict ? S_OK : doc.end(ec);
                if (hr==S_OK && !page.commit.empty() && !page.pass) after=range;
                if (hr==S_OK && page.pass && !invalidated) *eaten=FALSE;
                return hr;
            }
            ComPtr<ITfContextView> view;
            BOOL clipped = FALSE;
            if (ctx->GetActiveView(&view)==S_OK && view && view->GetTextExt(ec,range.Get(),&rect,&clipped)!=S_OK) rect = {};
            if (clipped) rect = {};
            return S_OK;
        });
        bool confirmed = channel.finish(applied && !invalidated,until);
        if (!confirmed || !applied || !valid()) return false;
        if (!page.preedit.empty()) doc.show(page.label,rect);
        else if (after && watch(ctx,after.Get())) {
            if (channel.predictions) doc.show(channel.menu,rect);
        } else { doc.owner.Reset(); channel.close(); }
        return true;
    }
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
        else if (iid == __uuidof(ITfTextInputProcessorEx))
            *out = static_cast<ITfTextInputProcessorEx*>(this);
        else if (iid == __uuidof(ITfKeyEventSink))
            *out = static_cast<ITfKeyEventSink*>(this);
        else if (iid == __uuidof(ITfCompositionSink)) *out = static_cast<ITfCompositionSink*>(this);
        else if (iid == __uuidof(ITfThreadMgrEventSink)) *out = static_cast<ITfThreadMgrEventSink*>(this);
        else if (iid == __uuidof(ITfTextEditSink)) *out = static_cast<ITfTextEditSink*>(this);
        else return E_NOINTERFACE;
        AddRef();
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE ActivateEx(ITfThreadMgr* mgr, TfClientId id, DWORD flags) override {
        // TSF ignores this HRESULT: leave the service disconnected on restricted activation.
        if (flags & (TF_TMAE_SECUREMODE | TF_TMAE_COMLESS | TF_TMAE_WOW16 | TF_TMAE_CONSOLE)) {
            if (keys) Deactivate();
            return E_ACCESSDENIED;
        }
        return Activate(mgr,id);
    }
    HRESULT STDMETHODCALLTYPE Activate(ITfThreadMgr* mgr, TfClientId id) override {
        if (!mgr || id == 0) return E_INVALIDARG;
        if (keys || changing) return E_UNEXPECTED;
        changing = true;
        ITfKeystrokeMgr* k = nullptr;
        HRESULT hr = mgr->QueryInterface(IID_PPV_ARGS(&k));
        if (SUCCEEDED(hr)) {
            hr = mgr->QueryInterface(IID_PPV_ARGS(&source));
            if (hr==S_OK) hr = source->AdviseSink(__uuidof(ITfThreadMgrEventSink),static_cast<ITfThreadMgrEventSink*>(this),&cookie);
#ifndef FUSION_TYPING_LAB
            if (hr==S_OK) hr = k->AdviseKeyEventSink(id, this, TRUE);
#endif
            if (hr==S_OK) { manager=mgr; keys=k; client=id; }
            else {
                if (cookie!=TF_INVALID_COOKIE) source->UnadviseSink(cookie);
                cookie=TF_INVALID_COOKIE; source.Reset(); k->Release();
            }
        }
        changing = false;
        return hr;
    }
    HRESULT STDMETHODCALLTYPE Deactivate() override {
        if (changing) return E_UNEXPECTED;
        if (!keys) return S_OK;
        changing = true;
        AddRef();
        invalidate();
#ifdef FUSION_TYPING_LAB
        HRESULT hr = S_OK;
#else
        HRESULT hr = keys->UnadviseKeyEventSink(client);
#endif
        HRESULT sink = source->UnadviseSink(cookie);
        if (SUCCEEDED(hr)) hr = sink;
        cookie=TF_INVALID_COOKIE; source.Reset(); manager.Reset();
        keys->Release();
        keys = nullptr;
        client = 0;
        changing = false;
        Release();
        return hr;
    }
    HRESULT STDMETHODCALLTYPE OnEndEdit(ITfContext*, TfEditCookie, ITfEditRecord*) override {
        if (anchor && !busy) invalidate();
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnCompositionTerminated(TfEditCookie,ITfComposition* c) override {
        if (!doc.ending && doc.composition.Get()==c) { doc.clear(); invalidate(); }
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnInitDocumentMgr(ITfDocumentMgr*) override { return S_OK; }
    HRESULT STDMETHODCALLTYPE OnUninitDocumentMgr(ITfDocumentMgr*) override { invalidate(); return S_OK; }
    HRESULT STDMETHODCALLTYPE OnPushContext(ITfContext*) override { invalidate(); return S_OK; }
    HRESULT STDMETHODCALLTYPE OnPopContext(ITfContext*) override { invalidate(); return S_OK; }
    HRESULT STDMETHODCALLTYPE OnSetFocus(ITfDocumentMgr*,ITfDocumentMgr*) override { invalidate(); return S_OK; }
    HRESULT STDMETHODCALLTYPE OnSetFocus(BOOL) override { invalidate(); return S_OK; }
    HRESULT STDMETHODCALLTYPE OnTestKeyDown(ITfContext* ctx, WPARAM vk, LPARAM flags, BOOL* e) override {
        if (!e) return E_POINTER;
        *e=FALSE;
        try {
            // Observing a chord disarms the tap even when TSF passes the chord through.
            if (!side(vk,flags)) shift.cancel();
            *e=ctx && keys && !busy && (side(vk,flags) || !eligible(ctx,vk,flags).empty());
            if (!*e && !busy && anchor && vk!=VK_MENU && vk!=VK_LMENU) invalidate();
        } catch (...) {}
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnTestKeyUp(ITfContext* ctx, WPARAM vk, LPARAM flags, BOOL* e) override {
        if (!e) return E_POINTER;
        *e=ctx && shift.pending && side(vk,flags)==shift.pending; return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnKeyDown(ITfContext* ctx, WPARAM vk, LPARAM flags, BOOL* e) override {
        if (!e) return E_POINTER;
        *e=FALSE;
        if (busy) { invalidated=true; return S_OK; }
        if (auto s=side(vk,flags)) {
            if (ctx && keys) shift.down(s,(flags&(1L<<30))!=0,shortcut());
            return S_OK;
        }
        shift.cancel();
        if (anchor && (vk==VK_MENU || vk==VK_LMENU) && GetKeyState(VK_CONTROL)>=0) return S_OK;
        bool ok=false;
        AddRef();
        try {
            LAB_STAGE("Pass through");
            auto token=eligible(ctx,vk,flags);
            busy=true;
            if (!token.empty()) ok=handle(ctx,token,e);
        } catch (...) {}
        busy=false;
        if (!ok || invalidated) invalidate();
        Release();
        return S_OK;
    }
    HRESULT STDMETHODCALLTYPE OnKeyUp(ITfContext* ctx, WPARAM vk, LPARAM flags, BOOL* e) override {
        if (!e) return E_POINTER;
        *e=FALSE;
        if (!shift.release(side(vk,flags),shortcut()) || !ctx || busy || !keys || changing || Clock::now()<retry) return S_OK;
        AddRef(); busy=true; bool ok=false; BOOL ignored=FALSE;
        try { ok=handle(ctx,"Shift",&ignored); } catch (...) {}
        busy=false;
        if (!ok || invalidated) invalidate();
        Release(); return S_OK;
    }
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

STDAPI DllCanUnloadNow() {
    return !objects.load() && !locks.load() ? S_OK : S_FALSE;
}
STDAPI DllGetClassObject(REFCLSID id, REFIID iid, void** out) {
    if (!out) return E_POINTER;
    *out = nullptr;
    if (id != service_id) return CLASS_E_CLASSNOTAVAILABLE;
    auto* f = new(std::nothrow) Factory;
    if (!f) return E_OUTOFMEMORY;
    HRESULT hr = f->QueryInterface(iid,out);
    f->Release();
    return hr;
}
