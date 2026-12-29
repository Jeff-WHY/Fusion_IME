use super::Engine;
use std::{ffi::c_void, panic::{catch_unwind, AssertUnwindSafe}, slice, str};

type Dispatch = extern "C" fn(*mut c_void, *const u8, usize, *mut u8, usize) -> usize;
unsafe extern "C" {
    fn serve_pipe(engine: *mut c_void, dispatch: Dispatch) -> i32;
}

extern "C" fn dispatch(ptr: *mut c_void, src: *const u8, n: usize, dst: *mut u8, cap: usize) -> usize {
    // server.cpp invokes synchronously, never concurrently; buffers live for this call only.
    let engine = unsafe { &mut *ptr.cast::<Engine>() };
    catch_unwind(AssertUnwindSafe(|| {
        if src.is_null() {
            engine.reset();
            engine.clients = Default::default();
            engine.epoch = 0;
            return 0;
        }
        let Ok(msg) = str::from_utf8(unsafe { slice::from_raw_parts(src, n) }) else { return 0 };
        let Some(reply) = engine.process(msg) else { return 0 };
        if reply.len() > cap { return 0; }
        unsafe { std::ptr::copy_nonoverlapping(reply.as_ptr(), dst, reply.len()) };
        reply.len()
    })).unwrap_or_else(|_| std::process::abort())
}

pub fn serve(engine: &mut Engine) -> ! {
    let code = unsafe { serve_pipe(std::ptr::from_mut(engine).cast(), dispatch) };
    std::process::exit(code)
}
