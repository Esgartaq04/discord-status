// The ticker is an alias, so "btc" finds Bitcoin in the same search the games use.
export const toCoins = (markets) =>
  markets.map((c) => ({ name: c.name, aliases: [c.symbol], ticker: c.symbol.toUpperCase(), logo: c.image }));

// shortcut: the 250 biggest coins, fetch more pages when smaller ones are needed.
export async function getCoins() {
  const res = await fetch('https://api.coingecko.com/api/v3/coins/markets?vs_currency=usd&order=market_cap_desc&per_page=250');
  if (!res.ok) throw new Error(`Could not get the coin list (HTTP ${res.status}). Wait a minute and try again.`);
  return toCoins(await res.json());
}

// Discord shows one status per application, so each coin borrows its own, by its place in the coin list.
// Only applications without an icon or a program Discord can detect, so no real game clashes with a coin.
export const coinApplication = (games, place) => games.filter((g) => !g.icon_hash && !g.executables?.length)[place]?.id;

// type 3 is "Watching", so this reads "Watching Bitcoin being Mined".
export const mining = (coin) => ({
  type: 3,
  name: `${coin.name} being Mined`,
  details: `${coin.name} (${coin.ticker})`,
  assets: { large_image: coin.logo },
});
