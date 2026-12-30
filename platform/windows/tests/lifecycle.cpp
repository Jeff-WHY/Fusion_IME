#include "../packaging/plan.h"
#include <cassert>
#include <array>
#include <cstdio>
using namespace plan;
// Synthetic inventory only. No filesystem, profile or account side effects.
struct Inventory {
    int owner=0, stable=7, originalDefault=9, sentinel=11;
    std::array<State,2> files{State::absent,State::absent};
    bool run(int version,bool remove,int stop=4) {
        if (!owner && !remove) owner=version;
        if (!owner && remove) return files[0]==State::absent && files[1]==State::absent;
        if (!stop--) return false;
        bool done=true;
        for(auto& f:files) {
            switch(reconcile(owner==version,remove,f)) {
            case Action::stage: f=State::owned;break;
            case Action::remove: f=State::absent;break;
            case Action::pending: case Action::refuse: done=false;break;
            case Action::skip: break;
            }
            if (!stop--) return false;
        }
        if(done && remove) owner=0;
        assert(stable==7 && originalDefault==9 && sentinel==11);
        return done;
    }
};
int main(){
    for(int stop=0;stop<=2;++stop){
        Inventory i;
        assert(!i.run(1,false,stop));assert(i.run(1,true));
        assert(i.run(1,false)&&i.run(1,false));
        assert(!i.run(1,true,stop));assert(i.run(1,true)&&i.run(1,true));
        assert(i.run(2,false));assert(!i.run(1,true));assert(i.owner==2);
        assert(!i.run(1,false));assert(i.run(2,true));assert(i.run(1,false));
        i.files.fill(State::absent);assert(i.run(1,true));
        assert(i.run(1,false));i.files[0]=State::locked;
        assert(!i.run(1,true)&&i.files[1]==State::absent&&i.owner==1);
        i.files[0]=State::unknown;assert(!i.run(1,true)&&i.files[0]==State::unknown);
        i.files[0]=State::owned;i.owner=-1;assert(!i.run(1,true)&&i.files[0]==State::owned);
        i.owner=0;assert(!i.run(1,true));
    }
    puts("PASS: file action model only; no Windows installation or rollback evidence");
}
