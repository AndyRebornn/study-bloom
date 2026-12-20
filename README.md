# Study Bloom

Study Bloom je desktopový študijný priestor v Ruste. Obsahuje predmety, kartičky s plánovaním opakovania, časovač a prehľad študijných relácií.

- [Web a stiahnutie](https://andyrebornn.github.io/study-bloom/)
- [Vydania pre Windows a macOS](https://github.com/AndyRebornn/study-bloom/releases)
- [Microsoft Store](https://apps.microsoft.com/detail/9NDK6RXNWDM7) po schválení vydania

## Spustenie zo zdrojového kódu

Nainštaluj stabilný Rust s Cargo a v tomto priečinku spusti

~~~sh
cargo run --locked
~~~

Rozhranie používa eframe a egui. Údaje sa ukladajú lokálne ako JSON. Cestu k súboru nájdeš v nastaveniach. Prvé spustenie vytvorí ukážkové predmety a kartičky. V nastaveniach môžeš všetky údaje vymazať a začať odznova.

## Inštalácia

Vo vydaniach sú pripravené tieto balíky

- **Windows** používa inštalátor pre 64 bitové počítače. Inštaluje do používateľského priečinka.
- **macOS** používa ZIP s aplikáciou pre Apple Silicon aj Intel. Rozbaľ ho a presuň aplikáciu do Applications.

Vydania sú zatiaľ bez podpisu vydavateľa. Operačný systém preto môže pri prvom spustení zobraziť upozornenie.

## Aktualizácie

Distribučné zostavenia kontrolujú posledné vydanie na GitHube pri spustení. Aktualizáciu možno spustiť z oznámenia alebo z nastavení. Aplikácia pred aktualizáciou uloží údaje a rozpracovaný čas a potom sa reštartuje. Kontrolu pri spustení možno vypnúť v nastaveniach.

Tlačidlo „Aktualizovať a reštartovať“ stiahne príslušný archív a nahradí spustiteľný súbor. Dáta zostávajú v pôvodnom používateľskom priečinku. Na macOS musí byť aplikácia zapisovateľná. Ikony starších inštalácií sa pri spustení novej distribučnej verzie obnovia, ak je priečinok zapisovateľný.

Verziu z Microsoft Store aktualizuje samotný Store. Táto verzia používa Cargo feature `store` a vlastnú aktualizáciu z GitHubu nevykonáva.

Vývojové zostavenia spustené cez `cargo run` sa samy neprepisujú. Funkciu inštalácie aktualizácie zapína Cargo feature `distribution`, ktorú používa zostavenie vydania. Na macOS musí mať používateľ právo zapisovať do nainštalovanej aplikácie.

## Nové vydanie

1. Zmeň verziu v `Cargo.toml` a aktualizuj `Cargo.lock`.
2. Ulož zmeny do vetvy `main` a odošli ich na GitHub.
3. Vytvor a odošli značku s rovnakou verziou, napríklad

~~~sh
git tag v1.1.0
git push origin v1.1.0
~~~

Workflow `Publish desktop release` zostaví Windows inštalátor a univerzálnu aplikáciu pre macOS. Zverejní tiež archívy so spustiteľným súborom pre aktualizáciu v aplikácii. Názvy archívov musia zostať zachované, pretože ich používa aktualizátor.

Windows úloha vytvorí aj samostatný artefakt `store-msix`. Ten stiahni z príslušného behu GitHub Actions a nahraj do existujúceho produktu Study Bloom v Partner Center. Nové vydanie pre Store sa odosiela na certifikáciu samostatne. Identita balíka je v `store/AppxManifest.xml`.

Snímky skutočného rozhrania pre Store sú v `store/screenshots`. Znovu ich vytvoríš spustením `cargo run --features store-art -- --store-art store/screenshots` na počítači s grafickým rozhraním. Používajú iba ukážkové údaje. Zdroj ikony je v `assets/study-bloom.svg` a PNG pre macOS a Store sa generujú skriptom `scripts/render-brand.swift`.

Web sa publikuje z priečinka `docs` vo vetve `main` cez GitHub Pages. Odkazy na stiahnutie vždy smerujú na posledné vydanie.

## Štruktúra

- `src/model.rs` obsahuje údaje, ukladanie a plánovanie kartičiek.
- `src/app.rs` obsahuje obrazovky a ovládanie aplikácie.
- `src/theme.rs` obsahuje modrú paletu, ikony a ilustrácie.
- `src/updates.rs` obsahuje kontrolu a inštaláciu vydaní.
- `src/motion.rs` obsahuje animácie ovládacích prvkov. V nastaveniach možno pohyb obmedziť.
- `docs/` obsahuje stránku na GitHub Pages.
- `installer/` a `scripts/` obsahujú prípravu inštalátorov a balíkov.

Písma Inter a Fraunces sú distribuované s licenciami SIL Open Font License v `assets/`.
