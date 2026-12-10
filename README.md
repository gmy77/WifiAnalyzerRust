# WiFi Analyzer Rust

Ricostruzione indipendente in Rust dell'esperienza osservabile di **WiFi Analyzer — Matt Hafner** per Windows.

Il progetto prende come riferimento le funzioni e il layout pubblicamente osservabili dell'app originale: elenco delle reti vicine, intensità in dBm, canali, bande 2,4/5/6 GHz, grafico del segnale e consiglio sul canale meno affollato.

Il codice è scritto da zero. Non include codice, icone, testi o asset dell'app originale.

## Stato

La build attuale è una dashboard autonoma per Windows:

- scansione tramite API WLAN native di Windows, con compatibilità client WLAN v2/v1, senza `netsh` e senza finestra terminale;
- rilevamento BSSID, SSID, RSSI in dBm, qualità, frequenza, canale e banda 2,4/5/6 GHz;
- sicurezza e cifratura ricavate dall'elenco WLAN disponibile quando Windows le espone;
- elenco filtrabile per SSID o BSSID, ordinabile per potenza, con reti nascoste e non protette opzionali;
- selezione di una rete con pannello dettagliato;
- rilevamento degli adattatori Wi-Fi e selezione dell'adattatore da analizzare;
- riepilogo della connessione attiva con BSSID, qualità e velocità RX/TX quando Windows lo rende disponibile;
- identificazione del protocollo della connessione, inclusi Wi-Fi 6/802.11ax e Wi-Fi 7/802.11be quando il driver lo comunica;
- grafico temporale del segnale più forte;
- grafico momentaneo o temporale, durata massima configurabile e limiti dBm regolabili;
- riepilogo rapido per banda con numero reti, massimo, media e minimo del segnale;
- rating dei canali che pesa numero e potenza delle reti sovrapposte;
- classifica visuale dei canali più disturbati con punteggio d'interferenza;
- tema chiaro/scuro, intervallo di scansione e preferenze salvate localmente.

Se il servizio WLAN nega l'accesso, l'app mostra l'errore nella dashboard e non avvia processi ausiliari. Sul PC usato per lo sviluppo `WlanOpenHandle` ha restituito il codice Windows 5: la build è corretta, ma l'accesso al servizio deve essere verificato nell'account o nell'installazione Windows in uso.

## Compilazione

Servono Rust stabile e Windows:

```powershell
cargo run --release
```

La build release produce un singolo eseguibile Windows in `target/release/wifi-analyzer-rust.exe`.

L'applicazione è progettata per altri PC Windows: non contiene il nome del router, l'SSID, il modello della scheda o indirizzi locali del computer di sviluppo. Rileva adattatori, reti, bande e protocollo a ogni avvio. Le funzioni non disponibili per un driver o per il servizio WLAN vengono segnalate senza interrompere l'applicazione.

## Riferimento

L'app di riferimento è WiFi Analyzer di Matt Hafner, distribuita tramite Microsoft Store. Questo progetto non è affiliato all'autore né a Microsoft.
