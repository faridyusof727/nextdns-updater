use reqwest::Client;
use tokio::time::{interval, Duration};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let url = std::env::var("NEXTDNS_UPDATE_URL").expect("NEXTDNS_UPDATE_URL not set");
    let client = Client::new();
    
    // Create an interval that ticks every 5 minutes
    let mut interval = interval(Duration::from_hours(12));

    loop {
        // Wait for the next tick
        interval.tick().await;
        
        println!("Updating IP address...");
        
        match client.get(&url).send().await {
            Ok(response) => {
                match response.text().await {
                    Ok(body) => println!("IP updated: {}", body),
                    Err(e) => eprintln!("Error reading response body: {}", e),
                }
            }
            Err(e) => eprintln!("Error making request: {}", e),
        }
    }
}
