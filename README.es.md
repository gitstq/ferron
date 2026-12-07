# Ferron

**Una pila de sistema compatible con Windows, segura en memoria, escrita desde cero en Rust.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> Estado: **pre-alpha / fase RFC.** Todavía no arranca. La fase RFC existe justamente para eso.

**Empieza por [MANIFESTO.md](MANIFESTO.md)** — ese es el argumento. Este archivo es el manual.

## Qué es esto

Una pila de sistema operativo construida desde cero:

1. **Rust desde la primera línea.** `unsafe` se trata como un recurso escaso: se enumera, se audita y se cuenta en CI.
2. **Habla NT ABI.** Carga binarios PE e implementa un subconjunto de las llamadas al sistema NT.
3. **El núcleo primero.** Gestión de memoria, planificador y modelo de objetos van antes que cualquier cosa con una ventana en pantalla.

## Qué no es

| No es | Por qué |
| --- | --- |
| Un fork o mod de Windows 11 | Windows es propietario: no se puede modificar, redistribuir ni descompilar. |
| Una capa de traducción tipo Wine | Construimos el núcleo mismo, no un envoltorio sobre Linux. |
| Una distribución de Linux con escritorio en Rust | La frontera de llamadas al sistema, el planificador y el modelo de objetos son nuestros. |
| Un proyecto de fin de semana | Es trabajo de una década. Lo decimos desde el principio. |

## Tres cosas, no una

| | Qué | Por qué existe |
| --- | --- | --- |
| 1 | **El núcleo** — NT ABI, Rust, núcleo primero | la cosa en sí |
| 2 | **La suite de conformidad** — especificaciones ejecutables del comportamiento NT | convierte «estamos haciendo un SO» en un número |
| 3 | **El registro de seguridad** — conteo público de `unsafe`, forzado en CI | hace refutable la afirmación central |

El marcador es la razón por la que se puede participar. La misma suite se ejecuta contra Ferron, ReactOS, Wine o una máquina virtual con Windows real, y produce una frase:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Una hoja de ruta es una promesa. Esa frase es evidencia. Detalle en [docs/conformance.md](docs/conformance.md).

## Hoja de ruta

| M0 arranque | M1 boot y memoria | M2 ejecución | M3 modelo de objetos | M4 E/S y disco | M5 ABI | M6 espacio de usuario | M7 ecosistema |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, specs | UEFI, paginación, heap | planificador, sincronización, IRQL | handles, conteo de referencias, IPC | IRP, drivers, NVMe | cargador PE, syscalls | kernel32, ventanas | GPU, red, drivers |

Cada hito termina con **una demo grabable**. Sin demo, no hay hito. Detalle en [ROADMAP.md](ROADMAP.md).

## Cómo participar

- **Escribe una spec.** La entrada más sencilla: elige un comportamiento NT documentado y escribe treinta líneas. No hace falta experiencia en núcleos.
- **Escribe un RFC.** Hoy la contribución más valiosa es el argumento, no el código.
- **Hazte cargo de un componente.** La tabla de propietarios está casi vacía, y las filas vacías son el cuello de botella.
- **Traduce.** Cada idioma necesita revisión de un nativo.
- **Prueba en hardware real.** A partir de M1, los informes de arranque son datos que no podemos generar nosotros.

Lee [CONTRIBUTING.md](CONTRIBUTING.md) antes de tu primer PR. Las reglas de **clean-room** no son una sugerencia.

## Legal y clean-room

Es una reimplementación clean-room. Sin binarios descompilados, sin código filtrado, sin código del WRK. La documentación pública está permitida, pero indica la fuente en el PR. Los commits deben ir firmados (`git commit -s`).

## Por qué «Ferron»

*ferron* es herrero, del latín *ferrum*, hierro. El nombre señala a quien trabaja el metal, no al metal.

## Licencia

MIT, ver [LICENSE](LICENSE).

---

*Esta traducción puede ir por detrás del original en inglés. Si encuentras un error, manda un PR.*
