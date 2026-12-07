# Ferron

**Uno stack di sistema compatibile con Windows, sicuro rispetto alla memoria, scritto da zero in Rust.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> Stato: **pre-alpha / fase RFC.** Non si avvia ancora. La fase RFC esiste esattamente per questo.

**Comincia da [MANIFESTO.md](MANIFESTO.md)** — quello è l'argomento. Questo file è il manuale.

## Cos'è

 Uno stack di sistema operativo costruito da zero:

1. **Rust dalla prima riga.** `unsafe` è trattato come una risorsa scarsa: enumerabile, verificabile, contabile in CI.
2. **Parla NT ABI.** Carica binari PE e implementa un sottoinsieme delle chiamate di sistema NT.
3. **Prima il kernel.** Gestione della memoria, scheduler e modello a oggetti vengono prima di qualunque cosa abbia una finestra sullo schermo.

## Cosa non è

| Non è | Perché |
| --- | --- |
| Un fork o una mod di Windows 11 | Windows è proprietario: niente modifiche, niente ridistribuzione, niente decompilazione. |
| Uno strato di traduzione tipo Wine | Costruiamo il kernel stesso, non un guscio sopra Linux. |
| Una distro Linux con desktop in Rust | Confine delle syscall, scheduler e modello a oggetti sono nostri. |
| Un progetto da weekend | È lavoro su scala decennale. Lo diciamo subito. |

## Tre cose, non una

| | Cosa | Perché esiste |
| --- | --- | --- |
| 1 | **Il kernel** — NT ABI, Rust, kernel prima | la cosa in sé |
| 2 | **La suite di conformità** — specifiche eseguibili del comportamento NT | trasforma «stiamo facendo un SO» in un numero |
| 3 | **Il registro di sicurezza** — conteggio pubblico di `unsafe`, imposto in CI | rende la tesi centrale confutabile |

Il tabellone è il motivo per cui si può partecipare. La stessa suite gira contro Ferron, ReactOS, Wine o una VM con Windows vero, e stampa una frase:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Una roadmap è una promessa. Quella frase è una prova. Dettagli in [docs/conformance.md](docs/conformance.md).

## Roadmap

| M0 avvio | M1 boot e memoria | M2 esecuzione | M3 modello a oggetti | M4 I/O e storage | M5 ABI | M6 userspace | M7 ecosistema |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, spec | UEFI, paginazione, heap | scheduler, sincronizzazione, IRQL | handle, conteggio riferimenti, IPC | IRP, driver, NVMe | loader PE, syscall | kernel32, finestre | GPU, rete, driver |

Ogni milestone si chiude con **una demo registrabile**. Niente demo, niente milestone. Dettagli in [ROADMAP.md](ROADMAP.md).

## Come partecipare

- **Scrivi una spec.** L'ingresso più semplice: prendi un comportamento NT documentato e scrivi trenta righe. Non serve esperienza di kernel.
- **Scrivi un RFC.** Oggi il contributo più prezioso è l'argomento, non il codice.
- **Prendi in carico un componente.** La tabella dei proprietari è quasi vuota, e le righe vuote sono il collo di bottiglia.
- **Traduci.** Ogni lingua ha bisogno di una rilettura madrelingua.
- **Prova su hardware reale.** Da M1 in poi, i rapporti di avvio sono dati che non possiamo produrre da soli.

Leggi [CONTRIBUTING.md](CONTRIBUTING.md) prima della prima PR. Le regole **clean-room** non sono un suggerimento.

## Legale e clean room

È una reimplementazione clean-room. Niente binari decompilati, niente codice trapelato, niente codice WRK. La documentazione pubblica è ammessa, ma cita la fonte nella PR. I commit devono essere firmati (`git commit -s`).

## Perché «Ferron»

*ferron* è il fabbro, dal latino *ferrum*, ferro. Il nome indica chi lavora il metallo, non il metallo.

## Licenza

MIT, vedi [LICENSE](LICENSE).

---

*Questa traduzione può essere indietro rispetto all'originale inglese. Trovato un errore? Manda una PR.*
