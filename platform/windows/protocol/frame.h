#pragma once
#include <cstdint>
#include <string_view>

namespace wire {
// One complete envelope. Never reinterpret a Rust structure or a UTF-8 byte
// offset as a TSF offset. Accept only canonical Unicode scalar encodings.
inline bool valid(std::string_view frame) {
    if (frame.size() < 5 || frame.size() > 65540) return false;
    std::uint32_t size = 0;
    for (unsigned i = 0; i < 4; ++i)
        size |= std::uint32_t(static_cast<unsigned char>(frame[i])) << (8*i);
    if (size != frame.size()-4) return false;
    unsigned fields = 1;
    for (std::size_t i = 4; i < frame.size();) {
        unsigned c = static_cast<unsigned char>(frame[i++]);
        if (c == 9) { if (++fields > 32) return false; continue; }
        if (c < 32 || c == 127) return false;
        if (c < 128) continue;
        if (c < 0xc2 || c > 0xf4) return false;
        unsigned n = c < 0xe0 ? 1 : c < 0xf0 ? 2 : 3;
        unsigned scalar = c & (0x3f >> n);
        if (frame.size()-i < n) return false;
        for (unsigned j = 0; j < n; ++j) {
            unsigned next = static_cast<unsigned char>(frame[i++]);
            if ((next & 0xc0) != 0x80) return false;
            scalar = (scalar << 6) | (next & 63);
        }
        if (scalar < 160 || (n == 2 && scalar < 0x800) || (n == 3 && scalar < 0x10000)
            || (scalar >= 0xd800 && scalar <= 0xdfff) || scalar > 0x10ffff) return false;
    }
    return true;
}

inline bool boundary(std::u16string_view text, std::size_t pos) {
    if (pos > text.size()) return false;
    for (std::size_t i = 0; i < text.size(); ++i) {
        if (text[i] < 0xd800 || text[i] > 0xdfff) continue;
        if (text[i] >= 0xdc00 || ++i == text.size() || pos == i ||
            text[i] < 0xdc00 || text[i] > 0xdfff) return false;
    }
    return true;
}
}
