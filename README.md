# Matopeli

Klassinen matopeli [Rustilla](https://www.rust-lang.org/) ja [macroquad](https://macroquad.rs/)-pelikirjastolla.

## Ohjaus

| Näppäin | Toiminto |
| --- | --- |
| Nuolet / WASD | Käännä matoa |
| P | Tauko / jatka |
| Välilyönti tai Enter | Uusi peli pelin päätyttyä |
| Esc | Lopeta |

## Pelin säännöt

- Syö punaisia ruokia: mato kasvaa ja pistemäärä nousee.
- Peli päättyy, jos mato osuu seinään tai itseensä.
- Vauhti kiihtyy sitä mukaa kun pisteitä kertyy.
- Paras tulos näkyy yläpalkissa pelin ajan.

## Ajaminen

```powershell
cargo run --release
```

## Kääntäminen jakelukelpoiseksi exe-tiedostoksi

```powershell
cargo build --release
```

Valmis ohjelma löytyy polusta `target\release\matopeli.exe`.

## Vaatimukset

- Rust (asennettu `rustup`-työkalulla)
- Windowsilla MSVC-työkaluketju (Visual Studio Build Tools) tai GNU-työkaluketju
