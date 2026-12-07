# Ferron

**Uma pilha de sistema compatível com Windows, segura em memória, escrita do zero em Rust.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · **Português (BR)** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> Estado: **pre-alpha / fase de RFC.** Ainda não inicializa. A fase de RFC existe exatamente para isso.

**Comece pelo [MANIFESTO.md](MANIFESTO.md)** — lá está o argumento. Este arquivo é o manual.

## O que é isto

Uma pilha de sistema operacional construída do zero:

1. **Rust desde a primeira linha.** `unsafe` é tratado como recurso escasso: dá para enumerar, auditar e contar no CI.
2. **Fala NT ABI.** Carrega binários PE e implementa um subconjunto das chamadas de sistema NT.
3. **Kernel primeiro.** Gerenciamento de memória, escalonador e modelo de objetos vêm antes de qualquer coisa com uma janela na tela.

## O que isto não é

| Não é | Por quê |
| --- | --- |
| Um fork ou mod do Windows 11 | O Windows é proprietário: não dá para modificar, redistribuir ou descompilar. |
| Uma camada de tradução tipo Wine | Construímos o kernel em si, não um invólucro sobre Linux. |
| Uma distro Linux com desktop em Rust | A fronteira de syscalls, o escalonador e o modelo de objetos são nossos. |
| Um projeto de fim de semana | É trabalho de uma década. Dizemos isso desde o começo. |

## Três coisas, não uma

| | O que | Por que existe |
| --- | --- | --- |
| 1 | **O kernel** — NT ABI, Rust, kernel primeiro | a coisa em si |
| 2 | **A suíte de conformidade** — especificações executáveis do comportamento NT | transforma «estamos fazendo um SO» em um número |
| 3 | **O registro de segurança** — contagem pública de `unsafe`, forçada no CI | torna a afirmação central refutável |

O placar é o motivo de dar para participar. A mesma suíte roda contra Ferron, ReactOS, Wine ou uma VM com Windows de verdade, e imprime uma frase:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Um roteiro é uma promessa. Essa frase é evidência. Detalhes em [docs/conformance.md](docs/conformance.md).

## Roteiro

| M0 base | M1 boot e memória | M2 execução | M3 modelo de objetos | M4 E/S e disco | M5 ABI | M6 espaço de usuário | M7 ecossistema |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, specs | UEFI, paginação, heap | escalonador, sincronização, IRQL | handles, contagem de referências, IPC | IRP, drivers, NVMe | loader PE, syscalls | kernel32, janelas | GPU, rede, drivers |

Cada marco termina com **uma demo gravável**. Sem demo, não é marco. Detalhes em [ROADMAP.md](ROADMAP.md).

## Como participar

- **Escreva uma spec.** A porta de entrada mais fácil: escolha um comportamento NT documentado e escreva trinta linhas. Não precisa de experiência com kernel.
- **Escreva um RFC.** Hoje a contribuição mais valiosa é o argumento, não o código.
- **Assuma um componente.** A tabela de donos está quase vazia, e linha vazia é gargalo.
- **Traduza.** Todo idioma precisa de revisão de um nativo.
- **Teste em hardware real.** A partir do M1, relatos de boot são dados que não conseguimos gerar sozinhos.

Leia [CONTRIBUTING.md](CONTRIBUTING.md) antes do primeiro PR. As regras de **clean-room** não são sugestão.

## Jurídico e clean-room

É uma reimplementação clean-room. Sem binários descompilados, sem código vazado, sem código do WRK. Documentação pública é permitida, mas cite a fonte no PR. Commits precisam de assinatura (`git commit -s`).

## Por que «Ferron»

*ferron* é ferreiro, do latim *ferrum*, ferro. O nome aponta para quem trabalha o metal, não para o metal.

## Licença

MIT, veja [LICENSE](LICENSE).

---

*Esta tradução pode estar atrás do original em inglês. Achou um erro, mande um PR.*
