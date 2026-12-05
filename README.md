# Matopeli

Klassinen matopeli [Rustilla](https://www.rust-lang.org/) ja [macroquad](https://macroquad.rs/)-pelikirjastolla.

[![Julkaise matopeli](https://github.com/arvov123/matopeli/actions/workflows/release.yml/badge.svg)](https://github.com/arvov123/matopeli/actions/workflows/release.yml)

## Lataa valmis peli

Windowsille: [viimeisin julkaisu](https://github.com/arvov123/matopeli/releases/latest) → `matopeli-windows-x64.exe`.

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

## Julkaiseminen

Työnkulku `.github/workflows/release.yml` kääntää pelin ja liittää exe-tiedoston GitHub-julkaisuun, kun versionumero työnnetään tagina:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

## Lisenssi

[MIT](LICENSE)
