use crate::discord::{Activity, Kind};
use crate::net::{get_json, NetError};
use crate::picker::Named;
use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Deserialize, PartialEq)]
pub struct Coin {
    pub name: String,
    symbol: String,
    image: String,
}

impl Named for Coin {
    fn name(&self) -> &str {
        &self.name
    }
    // The ticker is an alias, so "btc" finds Bitcoin.
    fn aliases(&self) -> &[String] {
        std::slice::from_ref(&self.symbol)
    }
}

// shortcut: the 250 biggest coins, fetch more pages when smaller ones are needed.
pub fn get_coins() -> Result<Vec<Coin>, String> {
    let query = [
        ("vs_currency", "usd"),
        ("order", "market_cap_desc"),
        ("per_page", "250"),
    ];
    get_json("https://api.coingecko.com/api/v3/coins/markets", &query, 20).map_err(|err| match err {
        NetError::Status(status) => {
            format!("Could not get the coin list (HTTP {status}). Wait a minute and try again.")
        }
        NetError::Unreachable => "Could not get the coin list. Are you online?".into(),
    })
}

pub fn mining(coin: &Coin) -> Activity {
    Activity {
        kind: Kind::Watching,
        fields: json!({
            "name": format!("{} being Mined", coin.name),
            "details": format!("{} ({})", coin.name, coin.symbol.to_uppercase()),
            "assets": { "large_image": coin.image },
        }),
        length: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picker::find;

    #[test]
    fn coins_are_found_by_name_or_ticker_and_shown_with_their_logo() {
        let coin = |name: &str, symbol: &str| Coin {
            name: name.into(),
            symbol: symbol.into(),
            image: format!("https://img/{symbol}.png"),
        };
        let coins = [coin("Bitcoin Cash", "bch"), coin("Bitcoin", "btc")];
        assert_eq!(find(&coins, "bitcoin").unwrap().symbol, "btc");
        let expected = json!({
            "name": "Bitcoin being Mined",
            "details": "Bitcoin (BTC)",
            "assets": { "large_image": "https://img/btc.png" },
        });
        assert_eq!(mining(find(&coins, "BTC").unwrap()).fields, expected);
    }
}
