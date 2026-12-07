# Ferron

**Ein speichersicherer, Windows-kompatibler System-Stack, von Grund auf in Rust geschrieben.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> Status: **pre-alpha / RFC-Phase.** Es bootet noch nicht. Genau dafür gibt es eine RFC-Phase.

**Fang mit [MANIFESTO.md](MANIFESTO.md) an** — das ist das Argument. Diese Datei ist das Handbuch.

## Was das ist

Ein Betriebssystem-Stack, von Grund auf gebaut:

1. **Rust ab der ersten Zeile.** `unsafe` wird als knappe Ressource behandelt: aufzählbar, prüfbar, in der CI zählbar.
2. **Spricht NT ABI.** Lädt PE-Binaries und implementiert eine Teilmenge der NT-Systemaufrufe.
3. **Kernel zuerst.** Speicherverwaltung, Scheduler und Objektmodell kommen vor allem, was ein Fenster auf dem Bildschirm hat.

## Was das nicht ist

| Kein | Warum |
| --- | --- |
| Fork oder Mod von Windows 11 | Windows ist proprietär: nicht änderbar, nicht weiterverteilbar, nicht dekompilierbar. |
| Übersetzungsschicht wie Wine | Wir bauen den Kernel selbst, keine Hülle über Linux. |
| Linux-Distribution mit Rust-Desktop | Syscall-Grenze, Scheduler und Objektmodell sind unsere eigenen. |
| Wochenendprojekt | Es ist Arbeit im Maßstab eines Jahrzehnts. Das sagen wir am Anfang. |

## Drei Dinge, nicht eins

| | Was | Warum es existiert |
| --- | --- | --- |
| 1 | **Der Kernel** — NT ABI, Rust, Kernel zuerst | die Sache selbst |
| 2 | **Die Konformitätssuite** — ausführbare Spezifikationen des NT-Verhaltens | macht aus „wir bauen ein OS" eine Zahl |
| 3 | **Das Sicherheitsregister** — öffentliche `unsafe`-Zählung, in der CI erzwungen | macht die Kernbehauptung widerlegbar |

Die Anzeigetafel ist der Grund, warum man mitmachen kann. Dieselbe Suite läuft gegen Ferron, ReactOS, Wine oder eine echte Windows-VM und gibt einen Satz aus:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Eine Roadmap ist ein Versprechen. Dieser Satz ist ein Beleg. Details in [docs/conformance.md](docs/conformance.md).

## Roadmap

| M0 Start | M1 Boot & Speicher | M2 Ausführung | M3 Objektmodell | M4 I/O & Speichermedien | M5 ABI | M6 Userspace | M7 Ökosystem |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, Specs | UEFI, Paging, Heap | Scheduler, Synchronisation, IRQL | Handles, Referenzzählung, IPC | IRP, Treiber, NVMe | PE-Loader, Syscalls | kernel32, Fenster | GPU, Netzwerk, Treiber |

Jeder Meilenstein endet mit **einer aufzeichenbaren Demo**. Keine Demo, kein Meilenstein. Details in [ROADMAP.md](ROADMAP.md).

## Wie man mitmacht

- **Schreib eine Spec.** Der einfachste Einstieg: dokumentiertes NT-Verhalten nehmen, dreißig Zeilen schreiben. Kernel-Erfahrung ist nicht nötig.
- **Schreib ein RFC.** Der wertvollste Beitrag ist derzeit das Argument, nicht der Code.
- **Übernimm eine Komponente.** Die Eigentümertabelle ist fast leer, und leere Zeilen sind der Engpass.
- **Übersetze.** Jede Sprache braucht muttersprachliches Gegenlesen.
- **Teste auf echter Hardware.** Ab M1 sind Boot-Berichte Daten, die wir selbst nicht erzeugen können.

Lies [CONTRIBUTING.md](CONTRIBUTING.md) vor deinem ersten PR. Die **Clean-Room-Regeln** sind keine Empfehlung.

## Recht und Clean Room

Das ist eine Clean-Room-Neuimplementierung. Keine dekompilierten Binaries, kein geleakter Quellcode, kein WRK-Code. Öffentliche Dokumentation ist erlaubt, aber nenne die Quelle im PR. Commits müssen signiert sein (`git commit -s`).

## Warum „Ferron"

*ferron* ist der Schmied, von lateinisch *ferrum*, Eisen. Der Name meint nicht das Eisen, sondern den, der es bearbeitet.

## Lizenz

MIT, siehe [LICENSE](LICENSE).

---

*Diese Übersetzung kann hinter dem englischen Original zurückliegen. Fehler gefunden? Schick einen PR.*
