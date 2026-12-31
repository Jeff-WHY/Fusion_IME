#include "../tsf/client.h"
#include <cstdio>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr,"failed line %d, error %lu\n",__LINE__,GetLastError()); return 1; } } while (0)
using namespace ipc;
int main() {
    Client client;
    auto deadline = [] { return Clock::now()+50ms; };
    for (int i=0;i<100 && !client.connected();++i) {
        if (!client.begin(deadline())) Sleep(20);
    }
    CHECK(client.connected());
    Client second;
    CHECK(!second.begin(deadline()));
    Page p;
    for (auto k : {"a","b","Space","a","b","Esc"}) {
        CHECK(client.key(k,p,deadline()));
        if (*k=='b') CHECK(p.preedit==L"ab" && p.label.find(L"\u660e")!=p.label.npos);
        if (*k=='S') CHECK(p.commit==L"\u660e" && !p.pass);
        if (*k=='E') CHECK(p.commit.empty() && p.preedit.empty() && !p.pass);
        CHECK(!client.key("a",p,deadline()));
        CHECK(client.finish(true,deadline()));
        CHECK(!client.finish(true,deadline()));
        if (*k=='b' && client.predictions==0) {
            static bool paused=false;
            if (!paused) { Sleep(31000); paused=true; }
        }
    }
    for (auto k : {"h","e","l","l","o","Space"}) {
        CHECK(client.key(k,p,deadline()));
        CHECK(client.finish(true,deadline()));
    }
    CHECK(p.commit==L"hello " && client.predictions==1 && client.menu.find(L"world")!=std::wstring::npos);
    CHECK(!client.key("P1",p,deadline()));
    CHECK(client.key("T1",p,deadline()) && p.commit==L"world ");
    CHECK(client.finish(true,deadline()));
    CHECK(!client.key("P1",p,deadline()));
    for (auto k : {"a","b","Space"}) {
        CHECK(client.key(k,p,deadline()) && client.finish(true,deadline()));
    }
    CHECK(client.shiftMask && client.menu.find(L"Shift+1")!=std::wstring::npos);
    CHECK(client.key("P1",p,deadline()) && p.commit==L"\u5929");
    CHECK(client.finish(true,deadline()));
    puts("PASS: shift-v2 Chinese Shift and English Tab over native pipe");
    CHECK(client.key("a",p,deadline()));
    CHECK(client.finish(false,deadline()));
    CHECK(!client.connected());
    puts("PASS: named pipe / session / candidate / single ack / abort");
}
