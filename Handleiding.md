# AirPods Switch

Klik één keer op de oortjes naast de klok om te verbinden of los te koppelen.
Groen betekent verbonden met Windows. Blauw betekent dat de AirPods Pro 3
een verbinding melden terwijl Windows ze niet als verbonden ziet. Dit gebeurt
bijvoorbeeld als je iPhone of Mac het overneemt. Welk apparaat het is, kan
Windows niet bepalen. Wit betekent dat er geen verbinding is gedetecteerd.
Na 15 seconden zonder nieuw Bluetooth-signaal vervalt de blauwe status.
Oranje betekent dat de app bezig is.
Bij rood is een actie mislukt. Houd de muis op het pictogram voor de status.

## Batterij van de AirPods Pro 3

Houd de muis boven de oortjes. Links, rechts en het doosje hebben ieder
een eigen percentage in stappen van 10%. ⚡ geeft aan dat het doosje bij de
laatste actuele meting aan het laden was. Als de waarde ontbreekt of de
meting ouder is dan 90 seconden, toont de app de laatste stand met de
leeftijd erbij (m voor minuten, u voor uren). Na 24 uur of een herstart
verschijnt een streepje tot de volgende meting. Open het doosje met beide oortjes erin bij de pc en wacht even. Beweeg
de muis zo nodig van het pictogram af en er weer naartoe.

De app leest lokale Bluetooth LE-berichten van AirPods Pro 3 in de buurt.
Bij meerdere sets van hetzelfde model kan de app ze verwisselen.
De naam van het gekozen audioapparaat bepaalt niet wie het bericht verzond.

## Van Mac, iPhone of iPad naar Windows

1. Doe de AirPods in en pauzeer wat er speelt. Beëindig een eventueel gesprek.
2. Klik op de witte of blauwe oortjes in Windows. Wacht tot ze groen zijn.
3. Blijft de verbinding op het Apple-apparaat hangen? Kies op de Mac
   Bedieningspaneel > Bluetooth > je AirPods om los te koppelen.
   Op iPhone of iPad kies je Instellingen > Bluetooth > ⓘ naast je AirPods
   > Verbreek verbinding. Klik daarna opnieuw in Windows.

## Van Windows naar Apple

1. Pauzeer eerst de audio zodat die niet hard via je luidsprekers verder speelt.
2. Klik op de groene oortjes. Wacht tot het pictogram wit of blauw wordt.
3. Kies op de Mac onder Bedieningspaneel > Geluid je AirPods.
   Open op iPhone of iPad het bedieningspaneel, tik bij de mediaspeler
   op AirPlay en kies je AirPods. Soms doet Apple dit al automatisch.

Windows kan de verbinding vrijgeven. Op welk apparaat je verder luistert,
kies je op het Apple-apparaat zelf. Gebruik hiervoor nooit 'Vergeet dit apparaat'
of 'Apparaat verwijderen'. Je bestaande koppelingen blijven bewaard.

## Als het niet lukt

- Rechtsklik op de oortjes en kies Opnieuw verbinden. De app probeert het
  automatisch een tweede keer. Controleer ook de accu en Bluetooth.
- Onder AirPods selecteren kies je de vermelding met jouw naam. De toevoeging
  'Find My' hoort bij de naam die Windows op deze pc toont.
- Bij geen geluid open je met Win + Ctrl + V de geluidsuitvoer. Sommige games
  en belapps hebben hun eigen uitvoerkeuze. Kies daar zo nodig de AirPods.
- Alleen bij de eerste koppeling van AirPods Pro 3 met een nieuwe pc
  open je het doosje met beide oortjes erin en tik je tweemaal op de voorkant
  tot het lampje wit knippert. Kies in Windows Bluetooth-instellingen >
  Apparaat toevoegen > Bluetooth en selecteer je AirPods.
- Staat het pictogram onder het pijltje ^ naast de klok? Sleep het naar de klok.
  Is de app afgesloten, zoek dan AirPods Switch in Start.

## Automatisch Bluetooth-herstel

Rechtsklik op de oortjes om 'Bluetooth automatisch herstellen (code 43)'
aan of uit te zetten. Dit werkt zolang de app draait. Bij aanhoudende
foutcode 43 start de app na ongeveer zes seconden een Windows-taak.
Die controleert de fout opnieuw en herstart alleen de ingestelde
MediaTek Bluetooth-adapter. Bluetooth-apparaten kunnen daarbij kort
hun verbinding verliezen. De pc blijft aan en je koppelingen blijven staan.

Oranje geeft aan dat de app op herstel wacht. Bij een mislukte poging
wordt het pictogram rood. Controleer dan de adapter in Apparaatbeheer.
Per storing volgt één poging, met minstens tien minuten tussen pogingen
zolang de app draait. Bij een uitgeschakelde radio, andere foutcodes
of gebruik op je Mac of iPhone doet de app niets aan de adapter.

Is de optie grijs? Sluit de app en voer BluetoothHerstel.ps1 uit in
PowerShell vanuit de uitgepakte map. Geef eenmalig beheerderstoestemming
en start de app opnieuw. De taak AirPodsSwitch-MediaTek43 draait op
aanvraag als SYSTEM en ondersteunt alleen de MediaTek Bluetooth-interface
met VID 0489, PID E0E2 en MI 00. Het apparaat-ID blijft lokaal.
Met .\BluetoothHerstel.ps1 -Verwijder verwijder je de taak en de lokale
instelling. Verwijderen.ps1 doet dit ook bij het verwijderen van de app.

## Voorkeuren

Rechtsklik voor automatisch starten, meldingen en audio omschakelen.
Bij automatisch omschakelen onthoudt de app tijdens deze sessie de uitvoer
van vóór het verbinden. Na verbreken probeert hij die te herstellen als die
nog beschikbaar is. De app neemt bij het starten geen AirPods over.
Fouten kunnen ook met uitgeschakelde gewone meldingen worden weergegeven.

Afsluiten stopt alleen de app. Voor verwijderen sluit je de app af en voer
je Verwijderen.ps1 uit in de projectmap. Je Bluetooth-koppeling blijft staan.
