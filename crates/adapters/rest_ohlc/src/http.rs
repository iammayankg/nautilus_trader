use nautilus_model::data::Bar;
use reqwest::Client;
use serde::Deserialize;

// TODO: Define the structure of the JSON response from the REST API.
// This should match the format of the OHLC data you expect to receive.
#[derive(Debug, Deserialize)]
pub struct OhlcData {
    // pub timestamp: i64,
    // pub open: f64,
    // pub high: f64,
    // pub low: f64,
    // pub close: f64,
    // pub volume: f64,
}

// TODO: Implement the logic to convert the raw `OhlcData` into the `Bar` model.
// This will involve mapping the fields from your API response to the `Bar` struct.
// fn ohlc_data_to_bar(data: OhlcData) -> Bar {
//     unimplemented!()
// }

/// Fetches OHLC data from a REST API.
///
/// # Arguments
///
/// * `base_url` - The base URL of the REST API.
/// * `symbol` - The trading symbol to fetch data for (e.g., "BTC-USD").
/// * `start_time` - The start time for the data in Unix timestamp format.
/// * `end_time` - The end time for the data in Unix timestamp format.
///
/// # Errors
///
/// This function will return an error if:
/// - The HTTP request fails.
/// - The response cannot be parsed into the `OhlcData` struct.
/// - The `OhlcData` cannot be converted into a `Bar`.
pub async fn fetch_ohlc_data(
    base_url: &str,
    symbol: &str,
    start_time: i64,
    end_time: i64,
) -> Result<Vec<Bar>, anyhow::Error> {
    // TODO: Construct the full URL for the API endpoint, including any necessary
    // query parameters such as the symbol, start time, and end time.
    let url = format!(
        "{}/ohlc?symbol={}&start={}&end={}",
        base_url, symbol, start_time, end_time
    );

    // TODO: Create an HTTP client and send a GET request to the API.
    // You may need to add headers for authentication or content type.
    let client = Client::new();
    let response = client.get(&url).send().await?;

    // TODO: Check if the request was successful and handle any potential errors.
    if !response.status().is_success() {
        // You can customize the error handling here based on the API's error responses.
        return Err(anyhow::anyhow!(
            "API request failed with status: {}",
            response.status()
        ));
    }

    // TODO: Parse the JSON response into a vector of `OhlcData` structs.
    // The structure of `OhlcData` should match the JSON response from your API.
    let ohlc_data: Vec<OhlcData> = response.json().await?;

    // TODO: Convert the raw `OhlcData` into a vector of `Bar` models.
    // You will need to implement the `ohlc_data_to_bar` function to perform
    // this conversion.
    // let bars: Vec<Bar> = ohlc_data
    //     .into_iter()
    //     .map(ohlc_data_to_bar)
    //     .collect();

    // For now, we return an empty vector as a placeholder.
    let bars = Vec::new();

    Ok(bars)
}