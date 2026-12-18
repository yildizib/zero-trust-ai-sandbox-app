//! Throwaway A14 trial: SQLCipher roundtrip. Synthetic data, temp file only.
use rusqlite::Connection;

fn main() {
    let path = std::env::temp_dir().join("zt-spike-sqlcipher.db");
    let _ = std::fs::remove_file(&path);
    let key = "x'2DD29CA851E7B56E4697B0E1F08507293D761A05CE4D1B628663F411A8086D99'";
    {
        let c = Connection::open(&path).unwrap();
        c.pragma_update(None, "key", key).unwrap();
        c.execute_batch(
            "CREATE TABLE t(v TEXT); INSERT INTO t VALUES ('synthetic-plaintext-marker');",
        )
        .unwrap();
        let v: String = c
            .query_row("PRAGMA cipher_version", [], |r| r.get(0))
            .unwrap();
        println!("cipher_version: {v}");
    }
    let raw = std::fs::read(&path).unwrap();
    println!(
        "plaintext marker visible in file: {}",
        raw.windows(25).any(|w| w == b"synthetic-plaintext-marker")
    );
    println!(
        "file starts with SQLite header: {}",
        raw.starts_with(b"SQLite format 3")
    );
    let c = Connection::open(&path).unwrap();
    c.pragma_update(
        None,
        "key",
        "x'0000000000000000000000000000000000000000000000000000000000000000'",
    )
    .unwrap();
    println!(
        "wrong key can read: {}",
        c.query_row("SELECT count(*) FROM t", [], |r| r.get::<_, i64>(0))
            .is_ok()
    );
    let c = Connection::open(&path).unwrap();
    c.pragma_update(None, "key", key).unwrap();
    println!(
        "right key can read: {}",
        c.query_row("SELECT v FROM t", [], |r| r.get::<_, String>(0))
            .is_ok()
    );
    let _ = std::fs::remove_file(&path);
}
