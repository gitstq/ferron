# Ferron

**Bezpieczny pamięciowo, zgodny z Windows stos systemowy, napisany od zera w Rust.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Polski** · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> Status: **pre-alpha / etap RFC.** Jeszcze się nie uruchamia. Etap RFC właśnie po to jest.

**Zacznij od [MANIFESTO.md](MANIFESTO.md)** — tam jest argument. Ten plik to instrukcja.

## Czym to jest

Stos systemu operacyjnego budowany od zera:

1. **Rust od pierwszej linii.** `unsafe` traktujemy jako zasób deficytowy: można go wyliczyć, przejrzeć i policzyć w CI.
2. **Mówi w NT ABI.** Ładuje binaria PE i implementuje podzbiór wywołań systemowych NT.
3. **Najpierw jądro.** Zarządzanie pamięcią, scheduler i model obiektów idą przed wszystkim, co ma okno na ekranie.

## Czym to nie jest

| Nie jest | Dlaczego |
| --- | --- |
| Forkiem ani modem Windows 11 | Windows jest zamknięty: nie da się go zmienić, redystrybuować ani dekompilować. |
| Warstwą tłumaczenia w rodzaju Wine | Budujemy samo jądro, a nie powłokę nad Linuksem. |
| Dystrybucją Linuksa z pulpitem w Rust | Granica wywołań systemowych, scheduler i model obiektów są nasze. |
| Projektem na weekend | To praca w skali dekady. Mówimy to od początku. |

## Trzy rzeczy, nie jedna

| | Co | Po co istnieje |
| --- | --- | --- |
| 1 | **Jądro** — NT ABI, Rust, jądro najpierw | sama rzecz |
| 2 | **Zestaw zgodności** — wykonywalne specyfikacje zachowania NT | zamienia „robimy system" w liczbę |
| 3 | **Rejestr bezpieczeństwa** — publiczny licznik `unsafe`, wymuszany w CI | czyni główną tezę falsyfikowalną |

Tablica wyników jest powodem, dla którego można dołączyć. Ten sam zestaw uruchamia się przeciwko Ferronowi, ReactOS, Wine albo prawdziwej maszynie wirtualnej z Windows i wypisuje jedno zdanie:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Plan to obietnica. To zdanie to dowód. Szczegóły w [docs/conformance.md](docs/conformance.md).

## Plan

| M0 start | M1 boot i pamięć | M2 wykonanie | M3 model obiektów | M4 I/O i dyski | M5 ABI | M6 przestrzeń użytkownika | M7 ekosystem |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, specyfikacje | UEFI, stronicowanie, sterta | scheduler, synchronizacja, IRQL | uchwyty, zliczanie referencji, IPC | IRP, sterowniki, NVMe | loader PE, syscall | kernel32, okna | GPU, sieć, sterowniki |

Każdy kamień milowy kończy się **nagrywalnym demo**. Nie ma demo, nie ma kamienia. Szczegóły w [ROADMAP.md](ROADMAP.md).

## Jak dołączyć

- **Napisz jedną specyfikację.** Najłatwiejsze wejście: weź udokumentowane zachowanie NT i napisz trzydzieści linii. Doświadczenie z jądrem nie jest potrzebne.
- **Napisz RFC.** Dziś najcenniejszy wkład to argument, nie kod.
- **Przejmij komponent.** Tabela właścicieli jest prawie pusta, a puste wiersze to wąskie gardło.
- **Tłumacz.** Każdy język potrzebuje korekty native speakera.
- **Testuj na prawdziwym sprzęcie.** Od M1 raporty z rozruchu to dane, których sami nie wygenerujemy.

Przeczytaj [CONTRIBUTING.md](CONTRIBUTING.md) przed pierwszym PR. Zasady **clean-room** nie są sugestią.

## Prawo i clean room

To reimplementacja clean-room. Żadnych zdekompilowanych binariów, żadnego wyciekłego kodu, żadnego kodu WRK. Publiczna dokumentacja jest dozwolona, ale w PR podaj źródło. Commity muszą być podpisane (`git commit -s`).

## Skąd nazwa

*ferron* to kowal, od łacińskiego *ferrum*, żelazo. Nazwa wskazuje nie na żelazo, lecz na tego, kto je kuje.

## Licencja

MIT, patrz [LICENSE](LICENSE).

---

*To tłumaczenie może być opóźnione wobec oryginału angielskiego. Znalazłeś błąd — wyślij PR.*
