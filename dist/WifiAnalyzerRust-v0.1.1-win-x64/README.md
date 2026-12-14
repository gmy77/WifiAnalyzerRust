# WiFi Analyzer Rust

Dashboard WLAN nativa per Windows, scritta in Rust e progettata come ricostruzione indipendente dell’esperienza d’uso di **WiFi Analyzer — Matt Hafner**.

Il progetto nasce dall’analisi delle funzioni pubblicamente documentate dell’app originale e reimplementa da zero una dashboard moderna per osservare reti, bande, canali, segnale e qualità della connessione.

> Progetto indipendente: non include codice, icone, testi o asset dell’app originale e non è affiliato a Matt Hafner o Microsoft.

## Funzioni principali

### Scansione WLAN

- API WLAN native di Windows, senza `netsh` e senza finestre terminale;
- compatibilità con client WLAN v2 e fallback v1;
- rilevamento dinamico degli adattatori disponibili;
- SSID, BSSID, RSSI in dBm, qualità, frequenza, canale e banda;
- supporto visuale per 2,4 GHz, 5 GHz e 6 GHz;
- sicurezza e cifratura quando esposte dal driver Windows;
- gestione esplicita di servizio WLAN non disponibile o accesso negato.

### Dashboard

- riepilogo della banda selezionata: reti, segnale massimo, media e minimo;
- rete connessa, BSSID, qualità e velocità RX/TX;
- riconoscimento del protocollo Wi‑Fi 4/5/6/7 quando il driver lo comunica;
- elenco filtrabile per SSID o BSSID;
- reti nascoste e non protette configurabili;
- ordinamento automatico per potenza;
- pannello dettagliato per ogni rete;
- tema chiaro/scuro e impostazioni persistenti.

### Grafici e canali

- grafico temporale del segnale;
- vista momentanea dei canali;
- durata massima e limiti dBm configurabili;
- rating del canale migliore;
- punteggio d’interferenza basato su numero e potenza delle reti sovrapposte;
- classifica visuale dei canali più disturbati;
- frequenze dei canali opzionali;
- conteggio reti, cifratura e colori dei grafici configurabili.

## Requisiti

- Windows 10/11 x64;
- adattatore Wi‑Fi gestito dal servizio WLAN di Windows;
- Rust stable solo per compilare dal sorgente.

L’app non richiede un router o una scheda specifici: rileva l’hardware e la rete presenti sul computer a ogni avvio. Le funzioni non supportate dal driver vengono mostrate come non disponibili senza interrompere la dashboard.

## Compilazione

```powershell
cargo build --release
```

L’eseguibile viene creato in:

```text
target/release/wifi-analyzer-rust.exe
```

Per avviarlo direttamente dal progetto:

```powershell
cargo run --release
```

## Pacchetto portabile

La release portabile contiene già eseguibile e documentazione:

```text
dist/WifiAnalyzerRust-v0.1.1-win-x64.zip
```

È sufficiente estrarre lo ZIP e avviare `WifiAnalyzerRust.exe`.

## Diagnostica WLAN

Se Windows restituisce il codice `5`, significa `ERROR_ACCESS_DENIED` — accesso negato al servizio WLAN. Non significa che la rete sia incompatibile o che il PC debba essere disconnesso. L’app mostra l’errore senza avviare processi ausiliari.

## Riferimento funzionale

- [Dashboard e simboli](https://matthafner.com/wifi-analyzer/help/dashboard)
- [Grafici](https://matthafner.com/wifi-analyzer/help/graphs)
- [Rating dei canali](https://matthafner.com/wifi-analyzer/help/rating)
- [Impostazioni](https://matthafner.com/wifi-analyzer/help/settings)

## Verifica locale

```powershell
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

## Licenza

Il repository non dichiara ancora una licenza di distribuzione. Non riutilizzare codice o asset proprietari dell’app di riferimento.
