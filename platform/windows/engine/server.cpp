#define FUSION_ENGINE_SERVER
#include "../protocol/pipe.h"

namespace {
using namespace ipc;
using Dispatch = size_t (*)(void*,const char*,size_t,char*,size_t);
// Only the engine thread invokes Rust. Cancel/drain on this thread, never in a host.
bool io(HANDLE pipe, bool write, char* data, DWORD size, DWORD& count, DWORD timeout) {
    Handle done;
    done.h = CreateEventW(nullptr,TRUE,FALSE,nullptr);
    if (!done) return false;
    OVERLAPPED op{}; op.hEvent = done.h;
    BOOL ok = write ? WriteFile(pipe,data,size,nullptr,&op) : ReadFile(pipe,data,size,nullptr,&op);
    if (!ok && GetLastError()!=ERROR_IO_PENDING) return false;
    if (!ok && WaitForSingleObject(done.h,timeout)!=WAIT_OBJECT_0) {
        CancelIoEx(pipe,&op);
        GetOverlappedResult(pipe,&op,&count,TRUE);
        return false;
    }
    return GetOverlappedResult(pipe,&op,&count,FALSE) != FALSE;
}
int serve(void* state, Dispatch dispatch) {
    Identity me;
    if (!me.read(GetCurrentProcess())) return 2;
    // Data, attributes and synchronize only; no FILE_CREATE_PIPE_INSTANCE access.
    auto acl = L"D:P(A;;0x00100183;;;" + me.logon + L")";
    PSECURITY_DESCRIPTOR sd = nullptr;
    if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(acl.c_str(),SDDL_REVISION_1,&sd,nullptr)) return 3;
    SECURITY_ATTRIBUTES attr{sizeof attr,sd,FALSE};
    Handle pipe;
    pipe.h = CreateNamedPipeW(me.name().c_str(),PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
        PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_REJECT_REMOTE_CLIENTS,1,65540,65540,0,&attr);
    LocalFree(sd);
    if (!pipe) return 4;
    std::vector<char> input(65540),output(65536);
    for (;;) {
        Handle connected, process;
        connected.h = CreateEventW(nullptr,TRUE,FALSE,nullptr);
        if (!connected) return 5;
        OVERLAPPED op{}; op.hEvent = connected.h;
        DWORD count = 0;
        if (!ConnectNamedPipe(pipe.h,&op)) {
            DWORD e = GetLastError();
            if (e == ERROR_NO_DATA) { DisconnectNamedPipe(pipe.h); continue; }
            if (e != ERROR_PIPE_CONNECTED && (e != ERROR_IO_PENDING || !GetOverlappedResult(pipe.h,&op,&count,TRUE))) return 6;
        }
        if (peer(pipe.h,true,me,process)) {
            DWORD timeout = 2000;
            while (io(pipe.h,false,input.data(),DWORD(input.size()),count,timeout)) {
                if (!wire::valid({input.data(),count}) || WaitForSingleObject(process.h,0)!=WAIT_TIMEOUT) break;
                bool applied = std::string_view(input.data()+4,count-4).rfind("Applied\t",0)==0;
                auto size = dispatch(state,input.data()+4,count-4,output.data(),output.size());
                if (!size || size > output.size()) break;
                std::string reply(output.data(),size);
                auto data = pack(reply);
                if (!wire::valid(data) || !io(pipe.h,true,data.data(),DWORD(data.size()),count,100) || count!=data.size()) break;
                // A visible, acknowledged composition belongs to the focused lab
                // window until blur or disconnect. A pending edit still expires.
                timeout = reply.rfind("Frame\t",0)==0 ? 250 :
                    (applied ? INFINITE : 2000);
            }
            dispatch(state,nullptr,0,nullptr,0);
        }
        DisconnectNamedPipe(pipe.h);
    }
}
}
extern "C" int serve_pipe(void* state, Dispatch dispatch, int labMode) noexcept {
    ipc::lab = labMode!=0;
    try { return serve(state,dispatch); } catch (...) { return 7; }
}
