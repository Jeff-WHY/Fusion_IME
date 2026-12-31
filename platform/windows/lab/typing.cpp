// Independent, non-registering desktop lab. Only messages from these two
// freshly created, ordinary RichEdit controls are ever routed to the engine.
#define FUSION_TYPING_LAB
#include "../tsf/service.cpp"
#include <richedit.h>
#include <imm.h>
#pragma comment(lib,"imm32.lib")
#include <cstdio>

namespace {
HWND editors[2]{}, statusLine;
Service* tip=nullptr;
HIMC prior[2]{};
// Configure only our own two public document contexts. Do not change the
// user's active language profile or keyboard list, even temporarily.
static bool isolateField(ITfThreadMgr* mgr,TfClientId id) {
    ComPtr<ITfDocumentMgr> doc;
    ComPtr<ITfContext> ctx;
    ComPtr<ITfCompartmentMgr> properties;
    ComPtr<ITfCompartment> disabled;
    VARIANT value{}; value.vt=VT_I4; value.lVal=1;
    return mgr->GetFocus(&doc)==S_OK && doc && doc->GetTop(&ctx)==S_OK && ctx &&
        ctx.As(&properties)==S_OK && properties->GetCompartment(GUID_COMPARTMENT_KEYBOARD_DISABLED,&disabled)==S_OK &&
        disabled && disabled->SetValue(id,&value)==S_OK;
}
static bool labPublicField(ITfContext* ctx) {
    HWND h=GetFocus();
    DWORD pid=0;
    ComPtr<ITfDocumentMgr> owner;
    ComPtr<ITfContext> top;
    return h && (h==editors[0] || h==editors[1]) && GetAncestor(h,GA_ROOT)==GetForegroundWindow() &&
        !(GetWindowLongPtrW(h,GWL_STYLE)&(ES_PASSWORD|ES_READONLY)) && !SendMessageW(h,EM_GETPASSWORDCHAR,0,0) &&
        GetWindowThreadProcessId(h,&pid)==GetCurrentThreadId() && pid==GetCurrentProcessId() &&
        ctx->GetDocumentMgr(&owner)==S_OK && owner && owner->GetTop(&top)==S_OK && top.Get()==ctx;
}
LRESULT CALLBACK windowProc(HWND hwnd,UINT msg,WPARAM wp,LPARAM lp) {
    switch (msg) {
    case WM_ACTIVATEAPP:
        if (!wp && tip) tip->OnSetFocus(FALSE);
        break;
    case WM_COMMAND:
        if (HIWORD(wp)==EN_KILLFOCUS && tip) tip->OnSetFocus(FALSE);
        break;
    case WM_CLOSE:
        for (int i : {0,1}) {
            if (prior[i]) ImmAssociateContext(editors[i],prior[i]);
            prior[i]=nullptr;
        }
        break;
    case WM_DESTROY: PostQuitMessage(0);return 0;
    }
    return DefWindowProcW(hwnd,msg,wp,lp);
}
int run(HINSTANCE instance,bool isolate) {
    ComPtr<ITfThreadMgrEx> mgr;
    TfClientId id=0;
    if (FAILED(CoCreateInstance(CLSID_TF_ThreadMgr,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&mgr))) ||
        FAILED(mgr->ActivateEx(&id,TF_TMAE_NOACTIVATETIP))) return 2;
    if (!LoadLibraryExW(L"msftedit.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32)) return 3;
    WNDCLASSW wc{}; wc.hInstance=instance;wc.lpszClassName=L"FusionTypingLab";
    wc.lpfnWndProc=windowProc;wc.hbrBackground=GetSysColorBrush(COLOR_WINDOW);
    wc.hCursor=LoadCursor(nullptr,IDC_ARROW);
    if (!RegisterClassW(&wc)) return 4;
    HWND window=CreateWindowW(wc.lpszClassName,L"Fusion | TSF typing lab - not a system keyboard",
        WS_OVERLAPPED|WS_SYSMENU|WS_CAPTION|WS_MINIMIZEBOX,60,80,850,480,nullptr,nullptr,instance,nullptr);
    if (!window) return 5;
    CreateWindowW(L"STATIC",L"Public examples only: ab Space   /   wirm 2   /   functoin Tab   /   functoin Enter   /   hello Space Tab",
        WS_CHILD|WS_VISIBLE,18,16,805,26,window,nullptr,instance,nullptr);
    statusLine=CreateWindowW(L"STATIC",L"Ready - click either field. No input is saved.",WS_CHILD|WS_VISIBLE,18,392,805,35,window,nullptr,instance,nullptr);
    HFONT font=CreateFontW(-28,0,0,0,FW_NORMAL,FALSE,FALSE,FALSE,DEFAULT_CHARSET,0,0,CLEARTYPE_QUALITY,0,L"Microsoft JhengHei UI");
    auto tsf=LoadLibraryExW(L"msctf.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32);
    auto setScope=tsf ? reinterpret_cast<HRESULT(WINAPI*)(HWND,InputScope)>(GetProcAddress(tsf,"SetInputScope")) : nullptr;
    if (!setScope) return 7;
    for (int i=0;i<2;i++) {
        auto h=CreateWindowExW(WS_EX_CLIENTEDGE,MSFTEDIT_CLASS,L"",WS_CHILD|WS_VISIBLE|WS_TABSTOP|ES_MULTILINE|ES_AUTOVSCROLL|ES_WANTRETURN,
            18,48+165*i,796,137,window,nullptr,instance,nullptr);
        if (!h) return 6;
        editors[i]=h;
        SendMessageW(h,EM_SETEDITSTYLE,SES_USECTF,SES_USECTF);
        SendMessageW(h,WM_SETFONT,(WPARAM)font,TRUE);
        if (FAILED(setScope(h,IS_DEFAULT))) return 7;
    }
    ComPtr<Service> service;service.Attach(new Service);
    ComPtr<ITfClientId> clients;
    TfClientId serviceClient=0;
    if (mgr.As(&clients)!=S_OK || clients->GetClientId(service_id,&serviceClient)!=S_OK || !serviceClient) return 9;
    if (service->Activate(mgr.Get(),serviceClient)!=S_OK) return 8;
    tip=service.Get();
    ShowWindow(window,SW_SHOW); SetFocus(editors[0]);
    if (isolate) {
        bool ok=true;
        for (int i : {1,0}) {
            SetFocus(editors[i]);
            if (GetFocus()!=editors[i] || !isolateField(mgr.Get(),id)) ok=false;
            prior[i]=ImmAssociateContext(editors[i],nullptr);
        }
        SetWindowTextW(statusLine,ok?L"Lab fields configured. Test ab and Shift before use.":L"Field isolation unavailable. Use an English keyboard.");
    }
    MSG msg{};
    while (GetMessageW(&msg,nullptr,0,0)>0) {
        if ((msg.message==WM_LBUTTONDOWN || msg.message==WM_RBUTTONDOWN) &&
            (msg.hwnd==editors[0] || msg.hwnd==editors[1])) tip->OnSetFocus(FALSE);
        bool down=msg.message==WM_KEYDOWN||msg.message==WM_SYSKEYDOWN;
        bool up=msg.message==WM_KEYUP||msg.message==WM_SYSKEYUP;
        if ((down||up) && (msg.hwnd==editors[0]||msg.hwnd==editors[1]) && msg.hwnd==GetFocus() && GetForegroundWindow()==window) {
            ComPtr<ITfDocumentMgr> doc;ComPtr<ITfContext> ctx;
            if (mgr->GetFocus(&doc)==S_OK && doc) doc->GetTop(&ctx);
            BOOL eaten=FALSE;
            if (ctx) {
                if (down) tip->OnKeyDown(ctx.Get(),msg.wParam,msg.lParam,&eaten);
                else tip->OnKeyUp(ctx.Get(),msg.wParam,msg.lParam,&eaten);
            }
            if (down) SetWindowTextW(statusLine,!ctx?L"No TSF context":eaten?L"TSF edit handled":tip->stage);
            if (eaten) continue;
        }
        TranslateMessage(&msg); DispatchMessageW(&msg);
    }
    tip=nullptr; service->Deactivate();
    mgr->Deactivate();DeleteObject(font);return 0;
}
}
int WINAPI wWinMain(HINSTANCE instance,HINSTANCE,LPWSTR args,int) {
    if (FAILED(OleInitialize(nullptr))) return 1;
    int rc=run(instance,wcscmp(args,L"--isolate")==0);
    if (rc) { wchar_t text[100];swprintf_s(text,L"Lab initialization failed at stage %d",rc);MessageBoxW(nullptr,text,L"Fusion",MB_OK); }
    OleUninitialize();return rc;
}
