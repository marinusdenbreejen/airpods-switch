# AirPods Switch voor Windows

Een kleine Windows 11-app in Rust. Klik op de oortjes naast de klok om je gekoppelde AirPods te verbinden of vrij te geven. De app kan de geluidsuitvoer mee omschakelen en de vorige uitvoer herstellen.

**[Download versie 1.2.0 voor Windows x64](./AirPodsSwitch-1.2.0-x64.zip?raw=1)** · [Nederlandstalige handleiding](Handleiding.md)

Pak het zipbestand uit. Start AirPodsSwitch.exe direct, of voer Installeren.ps1 uit voor een snelkoppeling in Start en automatisch starten bij aanmelden. De lokale build is niet digitaal ondertekend. Sluit de app af via de rechtermuisknop voordat je een update installeert of Verwijderen.ps1 uitvoert.

### Bediening

- **Linkerklik** verbindt of verbreekt de verbinding. Groen betekent verbonden met Windows. Blauw verschijnt als de AirPods Pro 3 een verbinding melden terwijl Windows is losgekoppeld, bijvoorbeeld bij overname door een iPhone of Mac. Na 15 seconden zonder nieuw signaal vervalt die indicatie. Wit betekent geen bekende verbinding, oranje bezig en rood een fout.
- **Rechterklik** opent de apparaatkeuze, Bluetooth-instellingen, voorkeuren en handleiding.
- **Muis boven het icoon** toont bij AirPods Pro 3 de laatste batterijmetingen voor links, rechts en het doosje. Open het doosje even om de meting te vernieuwen.

### Bereik en privacy

Getest op Windows 11 x64 met AirPods Pro 3 en een MediaTek-adapter. De app gebruikt klassieke Bluetooth-audioprofielen en Windows Core Audio. De beschikbaarheid verschilt per stuurprogramma. Voor de batterij leest de app de openbare velden van lokale Bluetooth LE-berichten van model 0x2027 in stappen van 10%. Bij een actuele laadmeting van het doosje verschijnt ⚡. Als een meting veroudert, zie je de laatst gemeten stand met de leeftijd erbij, maximaal 24 uur en tot de app sluit. Meerdere sets van hetzelfde model in de buurt kunnen tot verwisseling leiden. De app bewaart metingen alleen in het geheugen. Geen internetverbinding nodig.

### Zelf bouwen

Gebruik de stabiele Rust-toolchain voor Windows x64, bijvoorbeeld x86_64-pc-windows-gnu. Voer in PowerShell in de hoofdmap uit.

```powershell
cargo test --locked --release --manifest-path Broncode/Cargo.toml
cargo build --locked --release --manifest-path Broncode/Cargo.toml
Copy-Item Broncode/target/release/AirPodsSwitch.exe .
```

De optionele hardwaretest gebruikt een geopende case met beide AirPods Pro 3 erin.

```powershell
cargo test --locked --release --manifest-path Broncode/Cargo.toml battery::live -- --ignored --nocapture
```

Technische referenties voor [Bluetooth-audioprofielen](https://github.com/chrispoulter/bluetooth-audio-switch) en [de batterijvelden](https://github.com/AlexAli29/auricle/blob/main/docs/PROTOCOL.md).
