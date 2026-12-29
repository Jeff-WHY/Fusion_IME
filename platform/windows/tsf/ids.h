#pragma once
#include <windows.h>
#include <initguid.h>
#include <msctf.h>

static_assert(sizeof(void*) == 8, "x64 only");
#ifndef _M_X64
#error Use an x64 Windows SDK build
#endif
inline constexpr CLSID service_id = {0x354ba2d1,0x83bc,0x4f91,{0xb0,0xd9,0x3b,0xc3,0x61,0x4f,0x26,0x17}};
