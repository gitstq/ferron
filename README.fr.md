# Ferron

**Une pile système compatible Windows, sûre en mémoire, écrite de zéro en Rust.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> État : **pre-alpha / phase RFC.** Rien ne démarre encore. C'est précisément à quoi sert une phase RFC.

**Commencez par [MANIFESTO.md](MANIFESTO.md)** — c'est l'argument. Ce fichier est le manuel.

## Ce que c'est

Une pile de système d'exploitation construite de zéro :

1. **Du Rust dès la première ligne.** `unsafe` est traité comme une ressource rare : on peut l'énumérer, l'auditer et le compter en CI.
2. **Parle NT ABI.** Charge des binaires PE et implémente un sous-ensemble des appels système NT.
3. **Le noyau d'abord.** Gestion mémoire, ordonnanceur et modèle objet passent avant tout ce qui a une fenêtre à l'écran.

## Ce que ce n'est pas

| Ce n'est pas | Pourquoi |
| --- | --- |
| Un fork ou un mod de Windows 11 | Windows est propriétaire : ni modification, ni redistribution, ni décompilation. |
| Une couche de traduction façon Wine | Nous construisons le noyau lui-même, pas une coquille au-dessus de Linux. |
| Une distribution Linux avec un bureau en Rust | La frontière des appels système, l'ordonnanceur et le modèle objet sont les nôtres. |
| Un projet de week-end | C'est un travail à l'échelle d'une décennie. On le dit dès le départ. |

## Trois choses, pas une

| | Quoi | Pourquoi ça existe |
| --- | --- | --- |
| 1 | **Le noyau** — NT ABI, Rust, noyau d'abord | la chose elle-même |
| 2 | **La suite de conformité** — spécifications exécutables du comportement NT | transforme « on fait un OS » en un nombre |
| 3 | **Le registre de sûreté** — comptage public des `unsafe`, imposé en CI | rend l'affirmation centrale réfutable |

Le tableau de bord est la raison pour laquelle on peut rejoindre le projet. La même suite tourne contre Ferron, ReactOS, Wine ou une vraie VM Windows, et imprime une phrase :

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Une feuille de route est une promesse. Cette phrase est une preuve. Détails dans [docs/conformance.md](docs/conformance.md).

## Feuille de route

| M0 amorçage | M1 boot et mémoire | M2 exécution | M3 modèle objet | M4 E/S et stockage | M5 ABI | M6 espace utilisateur | M7 écosystème |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, specs | UEFI, pagination, tas | ordonnanceur, synchronisation, IRQL | handles, comptage de références, IPC | IRP, pilotes, NVMe | chargeur PE, syscalls | kernel32, fenêtres | GPU, réseau, pilotes |

Chaque jalon se termine par **une démo enregistrable**. Pas de démo, pas de jalon. Détails dans [ROADMAP.md](ROADMAP.md).

## Comment participer

- **Écrivez une spec.** L'entrée la plus simple : prenez un comportement NT documenté et écrivez trente lignes. Aucune expérience du noyau requise.
- **Écrivez un RFC.** Aujourd'hui, la contribution la plus utile est l'argument, pas le code.
- **Prenez un composant.** La table des propriétaires est presque vide, et une ligne vide est un goulot d'étranglement.
- **Traduisez.** Chaque langue a besoin d'une relecture native.
- **Testez sur du vrai matériel.** À partir de M1, les rapports de démarrage sont des données que nous ne pouvons pas produire nous-mêmes.

Lisez [CONTRIBUTING.md](CONTRIBUTING.md) avant votre première PR. Les règles **clean-room** ne sont pas une suggestion.

## Juridique et clean-room

C'est une réimplémentation clean-room. Pas de binaires décompilés, pas de code fuité, pas de code du WRK. La documentation publique est autorisée, mais citez la source dans la PR. Les commits doivent être signés (`git commit -s`).

## Pourquoi « Ferron »

*ferron* signifie forgeron, du latin *ferrum*, le fer. Le nom désigne celui qui travaille le métal, pas le métal.

## Licence

MIT, voir [LICENSE](LICENSE).

---

*Cette traduction peut être en retard sur l'original anglais. Une erreur ? Envoyez une PR.*
