use nautilus_rest_ohlc::http::fetch_ohlc_data;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize a simple logger to view output
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    println!("=== REST OHLC Adapter Example ===\n");

    // Define the parameters for the API call
    // TODO: Replace with a real base URL for an OHLC data provider.
    let base_url = "https://api.example.com/data";
    let symbol = "BTC-USD";
    let start_time = 1672531200; // January 1, 2023
    let end_time = 1672617600;   // January 2, 2023

    println!(
        "Fetching OHLC data for {} from {} to {}...",
        symbol, start_time, end_time
    );

    // Call the fetch_ohlc_data function
    // Note: This will currently fail because the API endpoint is a placeholder.
    // You will need to implement the actual API call logic in `src/http.rs`.
    match fetch_ohlc_data(base_url, symbol, start_time, end_time).await {
        Ok(bars) => {
            println!("\n[SUCCESS] Successfully fetched {} bars.", bars.len());
            // TODO: Once the data conversion is implemented, you can process the bars here.
            // for bar in bars {
            //     println!("{:?}", bar);
            // }
        }
        Err(e) => {
            println!("\n[ERROR] Failed to fetch OHLC data: {}", e);
            // The expected error here is a network error because the URL is not real.
        }
    }

    Ok(())
}