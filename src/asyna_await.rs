use reqwest;
use tokio;

// async fn → returns a Future (a lazy computation).
// .await → tells the runtime to wait (non-blocking) for the result.
// Tokio runtime drives all these futures concurrently using an event loop and thread pool.
// Usually does not block any thread, just reuses the same thread for many async tasks.

// Starts the async runtime automatically.
// Lets you write async fn main() directly.
#[tokio::main]
async fn fetch_url_executor() {
    // Run multiple async tasks concurrently
    let urls = vec![
        "https://www.rust-lang.org",
        "https://docs.rs",
        "https://crates.io",
    ];

    // Map URLs into async tasks
    let handles = urls.iter().map(|&url| fetch_url(url));

    // Run all tasks concurrently and wait for them to complete
    let results = futures::future::join_all(handles).await;

    for (i, result) in results.iter().enumerate() {
        match result {
            Ok(body) => println!("✅ [{}] Got {} bytes", i, body.len()),
            Err(e) => println!("❌ [{}] Failed: {}", i, e),
        }
    }
}

// Declares an asynchronous function returning a Future.
// Must .await the future to get the result.
async fn fetch_url(url: &str) -> Result<String, reqwest::Error> {
    println!("Fetching {}", url);
    // await keyword:
    // Suspends the async function until the future completes.
    // Doesn’t block the thread — the runtime schedules other tasks.
    let resp = reqwest::get(url).await?; // Await the HTTP response
    let body = resp.text().await?;       // Await the body
    Ok(body)
}

#[test]
fn test_fetch_urls(){
    fetch_url_executor()
}