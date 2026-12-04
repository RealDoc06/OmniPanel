//! Prints the TLS key exchange the engine's HTTP client negotiates with Cloudflare:
//! `cargo run -p omni-host --example tls_kex`
//!
//! Expect `kex=X25519MLKEM768` (hybrid post-quantum). Needs the network, so it is an
//! example rather than a test.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    omni_host::install_tls_provider();
    let trace = omni_host::http_client("tls_kex")
        .build()?
        .get("https://cloudflare.com/cdn-cgi/trace")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    for line in trace.lines().filter(|l| l.starts_with("kex=") || l.starts_with("tls=")) {
        println!("{line}");
    }
    Ok(())
}
