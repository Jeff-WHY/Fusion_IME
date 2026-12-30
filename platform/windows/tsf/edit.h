#pragma once
#include "ids.h"
#include "client.h"
#include "keys.h"
#include <textstor.h>
#include <inputscope.h>
#include <wrl/client.h>
#include <functional>

namespace {
using Microsoft::WRL::ComPtr;
using ipc::Clock;

// A retained callback after a rejected synchronous request has no callable
// target. No pipe operations or window creation inside DoEditSession.
class SyncEdit final : public Object<SyncEdit,ITfEditSession> {
    std::function<HRESULT(TfEditCookie)> action;
    bool called = false;
public:
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID iid,void** out) override {
        if (!out) return E_POINTER;
        *out = nullptr;
        if (iid!=IID_IUnknown && iid!=__uuidof(ITfEditSession)) return E_NOINTERFACE;
        *out = static_cast<ITfEditSession*>(this);
        AddRef(); return S_OK;
    }
    HRESULT STDMETHODCALLTYPE DoEditSession(TfEditCookie ec) override {
        if (called || !action) return E_UNEXPECTED;
        called = true;
        try { return action(ec); } catch (...) { return E_FAIL; }
    }
    template<class F> static bool run(ITfContext* ctx,TfClientId client,DWORD mode,F fn) {
        ComPtr<SyncEdit> edit;
        edit.Attach(new SyncEdit);
        edit->action = fn;
        HRESULT result = E_FAIL;
        HRESULT request = ctx->RequestEditSession(client,edit.Get(),TF_ES_SYNC|mode,&result);
        edit->action = nullptr;
        return request==S_OK && result==S_OK && edit->called;
    }
};

#ifdef FUSION_TYPING_LAB
// Only this host can attest its explicitly created public demo fields.
// Neither the declaration nor the fallback exists in the COM DLL.
static bool labPublicField(ITfContext* ctx);
#endif
inline bool ordinary(ITfContext* ctx,TfEditCookie ec,ITfRange* range) {
#ifdef FUSION_TYPING_LAB
    // The lab is the owner, not a third-party TIP. It explicitly set IS_DEFAULT
    // at creation and can check the two original HWNDs without an app property.
    return labPublicField(ctx);
#else
    ComPtr<ITfReadOnlyProperty> prop;
    if (ctx->GetAppProperty(GUID_PROP_INPUTSCOPE,&prop)!=S_OK || !prop) return false;
    VARIANT value; VariantInit(&value);
    ComPtr<ITfInputScope> scope;
    HRESULT read=prop->GetValue(ec,range,&value);
    if (read==S_OK && value.vt==VT_UNKNOWN && value.punkVal)
        value.punkVal->QueryInterface(IID_PPV_ARGS(&scope));
    VariantClear(&value);
    if (!scope) return false;
    InputScope* list = nullptr; UINT count = 0;
    bool ok = scope->GetInputScopes(&list,&count)==S_OK && count==1 && list && list[0]==IS_DEFAULT;
    CoTaskMemFree(list);
    return ok;
#endif
}

inline bool caret(ITfContext* ctx,TfEditCookie ec,ComPtr<ITfRange>& out) {
    TF_SELECTION sel{}; ULONG count = 0;
    if (ctx->GetSelection(ec,TF_DEFAULT_SELECTION,1,&sel,&count)!=S_OK || count!=1 || !sel.range) return false;
    out.Attach(sel.range);
    BOOL empty = FALSE;
    return !sel.style.fInterimChar && out->IsEmpty(ec,&empty)==S_OK && empty && ordinary(ctx,ec,out.Get());
}

inline bool samePoint(TfEditCookie ec,ITfRange* position,ITfRange* other) {
    LONG diff = 1;
    return position->CompareStart(ec,other,TF_ANCHOR_END,&diff)==S_OK && diff==0;
}

struct Document {
    ComPtr<ITfContext> owner;
    ComPtr<ITfComposition> composition;
    std::wstring previous;
    LONG previousCursor = 0;
    HWND popup = nullptr;
    uint64_t epoch = 1;
    bool ending = false;
    void hide() {
        HWND old = popup;
        popup = nullptr;
        if (old) DestroyWindow(old);
    }
    void clear() {
        ++epoch;
        hide();
        composition.Reset(); owner.Reset(); previous.clear();
    }
    ~Document() { hide(); }
    void show(const std::wstring& label,RECT rect) {
        hide();
        if (label.empty()) return;
        if (rect.bottom<=rect.top) {
            GUITHREADINFO ui{sizeof ui};
            if (!GetGUIThreadInfo(GetCurrentThreadId(),&ui) || !ui.hwndCaret || ui.hwndFocus!=GetFocus()) return;
            POINT point{ui.rcCaret.left,ui.rcCaret.bottom};
            if (!ClientToScreen(ui.hwndCaret,&point)) return;
            rect.left=point.x; rect.bottom=point.y;
        }
        RECT bounds{0,0,0,0};
        HDC dc=GetDC(nullptr);
        if (dc) {
            DrawTextW(dc,label.c_str(),int(label.size()),&bounds,DT_CALCRECT|DT_SINGLELINE|DT_NOPREFIX);
            ReleaseDC(nullptr,dc);
        }
        MONITORINFO mi{sizeof mi};
        int width=std::max(160,int(bounds.right)+28);
        int height=std::max(28,int(bounds.bottom)+8);
        if (GetMonitorInfoW(MonitorFromRect(&rect,MONITOR_DEFAULTTONEAREST),&mi)) {
            width=std::min(width,int(mi.rcWork.right-mi.rcWork.left));
            rect.left=std::clamp(rect.left,mi.rcWork.left,mi.rcWork.right-width);
            if (rect.bottom+height>mi.rcWork.bottom) rect.bottom=std::max(mi.rcWork.top,rect.top-height);
        }
        popup = CreateWindowExW(WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST,L"STATIC",label.c_str(),
            WS_POPUP|WS_BORDER|SS_LEFTNOWORDWRAP|SS_NOPREFIX,rect.left,rect.bottom,width,height,
            GetFocus(),nullptr,GetModuleHandleW(nullptr),nullptr);
        if (popup) ShowWindow(popup,SW_SHOWNOACTIVATE);
    }
    bool matches(TfEditCookie ec,ITfRange* selection,ComPtr<ITfRange>& range) {
        if (!composition || composition->GetRange(&range)!=S_OK || !range ) return false;
        ComPtr<ITfRange> check;
        LONG moved=0;
        if (range->Clone(&check)!=S_OK || check->Collapse(ec,TF_ANCHOR_START)!=S_OK ||
            check->ShiftEnd(ec,previousCursor,&moved,nullptr)!=S_OK || moved!=previousCursor ||
            !samePoint(ec,selection,check.Get())) return false;
        // Inspect only the range previously written by this service.
        wchar_t buf[513]; ULONG n = 0;
        return previous.size() < 512 && range->GetText(ec,0,buf,513,&n)==S_OK &&
            n==previous.size() && previous.compare(0,n,buf,n)==0;
    }
    HRESULT end(TfEditCookie ec) {
        auto current = composition;
        if (!current) return E_FAIL;
        ending = true;
        HRESULT result = current->EndComposition(ec);
        ending = false;
        if (result==S_OK) { composition.Reset(); owner.Reset(); previous.clear(); }
        return result;
    }
    // On disconnect/focus loss, end only our original composition, leaving
    // its raw text intact. Never write to a newly focused context.
    void abandon(TfClientId client) noexcept {
        ++epoch;
        auto old = owner;
        if (old && composition && !ending) {
            try { SyncEdit::run(old.Get(),client,TF_ES_READWRITE,[&](TfEditCookie ec){ return end(ec); }); }
            catch (...) {}
        }
        clear();
    }
};
}
