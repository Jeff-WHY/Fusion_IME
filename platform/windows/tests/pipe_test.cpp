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
    }
    CHECK(client.key("a",p,deadline()));
    CHECK(client.finish(false,deadline()));
    CHECK(!client.connected());
    puts("PASS: named pipe / session / candidate / single ack / abort");
}
