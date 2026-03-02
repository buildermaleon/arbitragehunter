use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "arbitragehunter")]
#[command(about = "Crypto arbitrage opportunity detector", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Scan for arbitrage opportunities
    Scan {
        /// Pairs to check (e.g., BTCUSDT)
        #[arg(short, long, default_value = "BTCUSDT,ETHUSDT,SOLUSDT")]
        pairs: String,
        
        /// Minimum profit threshold (%)
        #[arg(short, long, default_value = "0.1")]
        min_profit: f64,
        
        /// Update interval in seconds
        #[arg(short, long, default_value = "5")]
        interval: u64,
    },
    
    /// Show exchange prices
    Prices {
        /// Pair to show
        #[arg(short, long, default_value = "BTCUSDT")]
        pair: String,
    },
    
    /// Calculate profit for a trade
    Calc {
        /// Buy exchange
        #[arg(short, long)]
        buy: String,
        
        /// Sell exchange
        #[arg(short, long)]
        sell: String,
        
        /// Trading pair
        #[arg(short, long, default_value = "BTCUSDT")]
        pair: String,
        
        /// Amount to trade
        #[arg(short, long, default_value = "1000")]
        amount: f64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Price {
    pub exchange: String,
    pub pair: String,
    pub bid: f64,      // Best sell price
    pub ask: f64,      // Best buy price
    pub volume: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageOpportunity {
    pub pair: String,
    pub buy_exchange: String,
    pub sell_exchange: String,
    pub buy_price: f64,
    pub sell_price: f64,
    pub profit_percent: f64,
    pub profit_usd: f64,
}

pub struct ExchangePrices {
    prices: HashMap<String, HashMap<String, Price>>,
}

impl ExchangePrices {
    pub fn new() -> Self {
        Self { prices: HashMap::new() }
    }
    
    pub async fn fetch_binance(&self, pair: &str) -> Option<Price> {
        let url = format!("https://api.binance.com/api/v3/ticker/bookTicker?symbol={}", pair);
        let client = reqwest::Client::new();
        
        match client.get(&url).send().await {
            Ok(resp) => {
                if let Ok(data) = resp.json::<serde_json::Value>().await {
                    return Some(Price {
                        exchange: "binance".to_string(),
                        pair: pair.to_string(),
                        bid: data["bidPrice"].as_str()?.parse().ok()?,
                        ask: data["askPrice"].as_str()?.parse().ok()?,
                        volume: 0.0,
                    });
                }
            }
            Err(e) => tracing::warn!("Binance error: {}", e),
        }
        None
    }
    
    pub async fn fetch_coinbase(&self, pair: &str) -> Option<Price> {
        // Convert pair to Coinbase format (BTC-USD)
        let base = pair.strip_suffix("USDT").unwrap_or(pair);
        let url = format!("https://api.coinbase.com/v2/prices/{}-USD/spot", base);
        let client = reqwest::Client::new();
        
        match client.get(&url).send().await {
            Ok(resp) => {
                if let Ok(data) = resp.json::<serde_json::Value>().await {
                    let price: f64 = data["data"]["amount"].as_str()?.parse().ok()?;
                    return Some(Price {
                        exchange: "coinbase".to_string(),
                        pair: pair.to_string(),
                        bid: price * 0.999,  // Slightly lower for bid
                        ask: price * 1.001,  // Slightly higher for ask
                        volume: 0.0,
                    });
                }
            }
            Err(e) => tracing::warn!("Coinbase error: {}", e),
        }
        None
    }
    
    pub async fn fetch_kraken(&self, pair: &str) -> Option<Price> {
        // Convert pair to Kraken format (XBT/USDT)
        let base = pair.strip_suffix("USDT").unwrap_or(pair).replace("BTC", "XBT");
        let url = format!("https://api.kraken.com/0/public/Ticker?pair={}USDT", base);
        let client = reqwest::Client::new();
        
        match client.get(&url).send().await {
            Ok(resp) => {
                if let Ok(data) = resp.json::<serde_json::Value>().await {
                    if let Some(result) = data.get("result") {
                        if let Some(ticker) = result.as_object()?.values().next() {
                            let ask = ticker.get("a").and_then(|v| v.as_array())?.get(0)?.as_str()?.parse::<f64>().ok()?;
                            let bid = ticker.get("b").and_then(|v| v.as_array())?.get(0)?.as_str()?.parse::<f64>().ok()?;
                            return Some(Price {
                                exchange: "kraken".to_string(),
                                pair: pair.to_string(),
                                bid,
                                ask,
                                volume: 0.0,
                            });
                        }
                    }
                }
            }
            Err(e) => tracing::warn!("Kraken error: {}", e),
        }
        None
    }
    
    pub fn find_arbitrage(&self, pair: &str, min_profit: f64) -> Vec<ArbitrageOpportunity> {
        let mut opportunities = Vec::new();
        
        // Get prices from all exchanges
        let mut prices: Vec<Price> = Vec::new();
        
        // This would be populated from the fetched data
        // For now, return empty - actual implementation would use cached prices
        
        for i in 0..prices.len() {
            for j in 0..prices.len() {
                if i == j { continue; }
                
                let buy = &prices[i];
                let sell = &prices[j];
                
                // Buy at ask (lower price), sell at bid (higher price)
                let profit_percent = ((sell.bid - buy.ask) / buy.ask) * 100.0;
                
                if profit_percent >= min_profit {
                    opportunities.push(ArbitrageOpportunity {
                        pair: pair.to_string(),
                        buy_exchange: buy.exchange.clone(),
                        sell_exchange: sell.exchange.clone(),
                        buy_price: buy.ask,
                        sell_price: sell.bid,
                        profit_percent,
                        profit_usd: 0.0,  // Would calculate based on amount
                    });
                }
            }
        }
        
        opportunities.sort_by(|a, b| b.profit_percent.partial_cmp(&a.profit_percent).unwrap());
        opportunities
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::new(std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string())))
        .init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Scan { pairs, min_profit, interval } => {
            println!("🎯 Scanning for arbitrage opportunities...");
            println!("   Pairs: {}", pairs);
            println!("   Min profit: {}%", min_profit);
            println!("   Interval: {}s\n", interval);
            
            let pair_list: Vec<&str> = pairs.split(',').collect();
            
            loop {
                for pair in &pair_list {
                    let prices = ExchangePrices::new();
                    
                    // Fetch from multiple exchanges concurrently
                    let binance = prices.fetch_binance(pair);
                    let coinbase = prices.fetch_coinbase(pair);
                    let kraken = prices.fetch_kraken(pair);
                    
                    let (b, cb, kr) = tokio::join!(binance, coinbase, kraken);
                    
                    println!("📊 {} prices:", pair);
                    if let Some(p) = b { println!("   Binance:  bid=${:.2} ask=${:.2}", p.bid, p.ask); }
                    if let Some(p) = cb { println!("   Coinbase: bid=${:.2} ask=${:.2}", p.bid, p.ask); }
                    if let Some(p) = kr { println!("   Kraken:   bid=${:.2} ask=${:.2}", p.bid, p.ask); }
                    
                    // Calculate arbitrage
                    if let (Some(buy_ex), Some(sell_ex)) = (b.as_ref(), kr.as_ref()) {
                        let profit = ((sell_ex.bid - buy_ex.ask) / buy_ex.ask) * 100.0;
                        if profit >= min_profit {
                            println!("   ✅ ARBITRAGE: Buy on {} @ ${:.2}, Sell on {} @ ${:.2} = {:.2}% profit",
                                    buy_ex.exchange, buy_ex.ask, sell_ex.exchange, sell_ex.bid, profit);
                        }
                    }
                    println!();
                }
                
                tokio::time::sleep(tokio::time::Duration::from_secs(interval)).await;
            }
        }
        
        Commands::Prices { pair } => {
            let prices = ExchangePrices::new();
            
            println!("📊 Current prices for {}:\n", pair);
            
            let (b, cb, kr) = tokio::join!(
                prices.fetch_binance(&pair),
                prices.fetch_coinbase(&pair),
                prices.fetch_kraken(&pair)
            );
            
            if let Some(p) = b { println!("Binance:  bid=${:.2} ask=${:.2}", p.bid, p.ask); }
            if let Some(p) = cb { println!("Coinbase: bid=${:.2} ask=${:.2}", p.bid, p.ask); }
            if let Some(p) = kr { println!("Kraken:   bid=${:.2} ask=${:.2}", p.bid, p.ask); }
        }
        
        Commands::Calc { buy, sell, pair, amount } => {
            println!("💰 Arbitrage Calculation");
            println!("   Buy on:  {}", buy);
            println!("   Sell on: {}", sell);
            println!("   Pair:    {}", pair);
            println!("   Amount:  ${}\n", amount);
            
            // Fetch prices
            let prices = ExchangePrices::new();
            
            let buy_price = match buy.as_str() {
                "binance" => prices.fetch_binance(&pair).await,
                "coinbase" => prices.fetch_coinbase(&pair).await,
                "kraken" => prices.fetch_kraken(&pair).await,
                _ => None,
            };
            
            let sell_price = match sell.as_str() {
                "binance" => prices.fetch_binance(&pair).await,
                "coinbase" => prices.fetch_coinbase(&pair).await,
                "kraken" => prices.fetch_kraken(&pair).await,
                _ => None,
            };
            
            match (buy_price, sell_price) {
                (Some(buy), Some(sell)) => {
                    let cost = amount / buy.ask;
                    let revenue = cost * sell.bid;
                    let profit = revenue - amount;
                    let profit_pct = (profit / amount) * 100.0;
                    
                    println!("📈 Results:");
                    println!("   Buy price:  ${:.2}", buy.ask);
                    println!("   Sell price: ${:.2}", sell.bid);
                    println!("   Cost:       ${:.2}", amount);
                    println!("   Revenue:    ${:.2}", revenue);
                    println!("   Profit:     ${:.2} ({:.2}%)", profit, profit_pct);
                }
                _ => println!("❌ Could not fetch prices from one or both exchanges"),
            }
        }
    }
    
    Ok(())
}
