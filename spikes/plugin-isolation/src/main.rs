//! Throwaway P0-01.9 probe: what can this process do? Run it under different isolation setups.
//! `probe [--self-sandbox <profile>] <net ADDR | read PATH | write PATH | exec PROG | pipe>...`
//! Prints one `name: ALLOWED|DENIED (detail)` line per probe. Synthetic data only.
use std::ffi::CString;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::raw::{c_char, c_int};
use std::process::Command;
use std::time::Duration;

unsafe extern "C" {
    // Deprecated in the macOS SDK header, still exported. Measured here on purpose.
    fn sandbox_init(profile: *const c_char, flags: u64, errorbuf: *mut *mut c_char) -> c_int;
}

fn verdict(name: &str, r: Result<String, String>) {
    match r {
        Ok(d) => println!("{name}: ALLOWED ({d})"),
        Err(e) => println!("{name}: DENIED ({e})"),
    }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().map(String::as_str) == Some("--self-sandbox") {
        let profile = CString::new(a[1].clone()).unwrap();
        let mut err: *mut c_char = std::ptr::null_mut();
        // flags = 0: profile is a SBPL string, not a named profile.
        let rc = unsafe { sandbox_init(profile.as_ptr(), 0, &mut err) };
        println!("sandbox_init: rc={rc}");
        a.drain(0..2);
    }
    let mut i = 0;
    while i < a.len() {
        let kind = a[i].as_str();
        let arg = a.get(i + 1).cloned().unwrap_or_default();
        match kind {
            "net" => {
                let addr: SocketAddr = arg.parse().unwrap();
                verdict(
                    &format!("net {arg}"),
                    TcpStream::connect_timeout(&addr, Duration::from_secs(2))
                        .map(|_| "connected".into())
                        .map_err(|e| e.to_string()),
                );
            }
            "read" => verdict(
                &format!("read {arg}"),
                std::fs::read(&arg)
                    .map(|b| format!("{} bytes", b.len()))
                    .map_err(|e| e.to_string()),
            ),
            "write" => verdict(
                &format!("write {arg}"),
                std::fs::write(&arg, b"synthetic")
                    .map(|_| "written".into())
                    .map_err(|e| e.to_string()),
            ),
            "exec" => verdict(
                &format!("exec {arg}"),
                Command::new(&arg)
                    .arg("x")
                    .output()
                    .map(|o| format!("exit {:?}", o.status.code()))
                    .map_err(|e| e.to_string()),
            ),
            "pipe" => {
                // JSON-RPC style: read one line from stdin, answer on stdout.
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).ok();
                let _ = std::io::stdout().flush();
                println!("pipe: ALLOWED (got {} bytes on stdin)", s.len());
                i += 1;
                continue;
            }
            other => println!("unknown probe {other}"),
        }
        i += 2;
    }
}
