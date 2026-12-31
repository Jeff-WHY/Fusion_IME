use super::Engine;
use std::{ffi::c_void, panic::{catch_unwind, AssertUnwindSafe}, slice, str};

#[cfg(feature = "tsf-pipe")]
type Dispatch = extern "C" fn(*mut c_void, *const u8, usize, *mut u8, usize) -> usize;
#[cfg(feature = "tsf-pipe")]
unsafe extern "C" {
    fn serve_pipe(engine: *mut c_void, dispatch: Dispatch, lab: i32) -> i32;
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

#[cfg(feature = "tsf-pipe")]
pub fn serve(engine: &mut Engine) -> ! {
    let lab = std::env::args_os().any(|arg| arg == "--typing-lab");
    let code = unsafe { serve_pipe(std::ptr::from_mut(engine).cast(), dispatch, lab as i32) };
    std::process::exit(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::{from_mut, null, null_mut};

    #[test]
    fn connection_boundary() {
        let mut engine = Engine {
            session: crate::fixture().unwrap(), spacing: Default::default(),
            generation: 17, clients: Default::default(), owner: None,
            epoch: 0, pending: None, snapshot: 0,
        };
        let ptr = from_mut(&mut engine).cast();
        let call = |msg: &str| {
            let mut out = [0; 2048];
            let n = dispatch(ptr, msg.as_ptr(), msg.len(), out.as_mut_ptr(), out.len());
            String::from_utf8(out[..n].to_vec()).unwrap()
        };
        for _ in 0..2 {
            assert!(call("Hello\t1\t1\t0\tshift-v2").starts_with("Ready\t1\t1\t0\tshift-v2\t17"));
            assert!(call("Focus\t1\t17\t83\t4\t1\t1").starts_with("Ok\t"));
            let a = call("Key\t1\t17\t83\t4\t2\t1\ta");
            assert!(a.contains("\thandled\ta\t1\t"));
            assert!(call("Applied\t1\t17\t83\t4\t3\t1\t2").starts_with("Ok\t"));
            assert!(call("Key\t1\t17\t83\t4\t4\t1\tb").contains("\t1\t明"));
            // A disconnected host must not leave preedit or a pending edit behind.
            assert_eq!(dispatch(ptr, null(), 0, null_mut(), 0), 0);
        }
    }
}
