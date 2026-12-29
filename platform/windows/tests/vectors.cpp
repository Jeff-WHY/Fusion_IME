#include "../protocol/frame.h"
#include <cassert>
#include <fstream>
#include <string>

int main(int argc, char** argv) {
    assert(argc == 2);
    std::ifstream vectors(argv[1]);
    std::string kind, hex;
    unsigned count = 0;
    while (vectors >> kind >> hex) {
        std::string data;
        for (std::size_t i = 0; i < hex.size(); i += 2)
            data += static_cast<char>(std::stoul(hex.substr(i,2), nullptr, 16));
        assert(wire::valid(data) == (kind == "ok"));
        ++count;
    }
    assert(count >= 10);
    constexpr std::u16string_view text = u"\U00028ce8e\u0301";
    assert(wire::boundary(text,0) && !wire::boundary(text,1));
    assert(wire::boundary(text,2) && wire::boundary(text,4) && !wire::boundary(text,5));
    assert(!wire::boundary(std::u16string(1,0xd800),0));
}
