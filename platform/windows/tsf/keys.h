#pragma once
#include <cstdint>
#include <string>
#include <chrono>

namespace keys {
// The first VM path deliberately accepts only unmodified Latin input and
// composition controls. No layout guessing for dead keys or AltGr.
inline std::string token(unsigned vk, bool active, bool modified, bool repeated) {
    if (modified) return {};
    if (vk >= 'A' && vk <= 'Z') return std::string(1,char(vk-'A'+'a'));
    if (!active) return {};
    if (vk == 8) return "Backspace";
    if (vk == 37) return "Left";
    if (vk == 39) return "Right";
    if (vk == 38) return "Up";
    if (vk == 40) return "Down";
    if (repeated) return {};
    if (vk >= '1' && vk <= '5') return std::string(1,char(vk));
    switch (vk) {
    case 9: return "Tab";
    case 13: return "Enter";
    case 27: return "Esc";
    case 32: return "Space";
    default: return {};
    }
}

// One request may enter the write callback once. After SetText starts,
// failures have unknown write status and must not cause key reinjection.
struct Attempt {
    uint64_t epoch;
    bool started = false;
    bool claim(uint64_t current, bool sameSelection, bool inTime) {
        if (started || current!=epoch || !sameSelection || !inTime) return false;
        started = true;
        return true;
    }
};
}

namespace keys {
struct ShiftTap {
    using Clock=std::chrono::steady_clock;
    Clock::time_point pressed{};
    unsigned pending = 0;
    void cancel() { pending=0; }
    void down(unsigned side, bool repeated, bool chord, Clock::time_point now=Clock::now()) {
        pressed=now;
        pending = (!pending && side && !repeated && !chord) ? side : 0;
    }
    bool release(unsigned side, bool chord, Clock::time_point now=Clock::now()) {
        bool tap = side && pending==side && !chord && now>=pressed && now-pressed<std::chrono::milliseconds(500);
        cancel(); return tap;
    }
};
}

namespace keys {
inline std::string prediction(unsigned vk,bool shift,bool shortcut,bool repeat,bool tab,uint64_t mask) {
    if (shortcut || repeat) return {};
    if (vk==9 && !shift && tab) return "T1";
    if (shift && vk>='1' && vk<='5' && (mask & (1u<<(vk-'1')))) return std::string("P")+char(vk);
    return {};
}
}
