#include "../tsf/keys.h"
#include <cassert>
int main() {
    using keys::token;
    for (unsigned key : {8u,9u,13u,27u,32u,38u,40u,49u,53u}) {
        assert(token(key,false,false,false).empty());
        assert(!token(key,true,false,false).empty());
        assert(token(key,true,true,false).empty());
    }
    assert(token('A',false,false,false)=="a" && token('B',true,false,false)=="b");
    assert(token('A',false,true,false).empty());
    assert(token(32,true,false,true).empty());
    assert(token(40,true,false,true)=="Down");
    assert(token(9,true,false,false)=="Tab" && token(13,true,false,false)=="Enter");
    keys::ShiftTap shift;
    for(unsigned side:{1u,2u}) {
        shift.down(side,false,false); assert(shift.release(side,false));
        assert(!shift.release(side,false));
        shift.down(side,false,false); shift.cancel(); assert(!shift.release(side,false));
        shift.down(side,false,false); shift.down(side,true,false); assert(!shift.release(side,false));
        shift.down(side,false,true); assert(!shift.release(side,false));
        shift.down(side,false,false); assert(!shift.release(3-side,false));
    }
    assert(token(37,true,false,false)=="Left" && token(39,true,false,false)=="Right");
    keys::Attempt a{1};
    assert(!a.claim(2,true,true) && !a.claim(1,false,true) && !a.claim(1,true,false));
    assert(a.claim(1,true,true) && !a.claim(1,true,true));
}
