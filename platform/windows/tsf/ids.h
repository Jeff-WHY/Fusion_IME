#pragma once
#include <windows.h>
#include <initguid.h>
#include <msctf.h>

static_assert(sizeof(void*) == 8, "x64 only");
#ifndef _M_X64
#error Use an x64 Windows SDK build
#endif
inline constexpr CLSID service_id = {0x2c9e427a,0xa3ea,0x4b5e,{0xb0,0xd9,0x3b,0xc3,0x61,0x4f,0x26,0x17}};
