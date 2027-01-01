<!-- =============================================================================
EH3D-COMPONENT-INTELLIGENCE
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_COMPONENT_INTELLIGENCE_BANNER.svg" alt="EH3D-COMPONENT-INTELLIGENCE banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-COMPONENT-INTELLIGENCE

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### EH3D-COMPONENT-INTELLIGENCE: uma base de dados técnica de componentes eletrónicos em que cada valor diz de onde vem. Código inicial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-270-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que corre hoje:** uma biblioteca Rust e uma linha de comandos que importam uma lista de peças de um ficheiro CSV para uma base de dados JSON guardada como ficheiro junto do projeto (`import`, `check-csv`, `list`) e que encontram o que está errado numa base: identidades duplicadas, observações sem fonte, fontes que discordam, registos marcados como verificados com algo pendente e registos sem origem ou licença registadas; recusam exportar dados sem licença e nunca substituem um ficheiro existente sem uma ordem explícita. Tudo foi testado apenas com dados feitos pelos próprios testes e com os ficheiros pequenos de `examples/`. Um registo pode apontar para os símbolos e pegadas de bibliotecas EAGLE e KiCad existentes, através do índice que o `phoenix libindex` escreve (`link`, `check-links`, em oito idiomas): mostram o que falta, o que mudou e se há mais pinos do que pads. O que não existe: outros formatos de importação (só o CSV de `docs/CSV_FORMAT.md`) e a verificação de que pino vai para que pad. Uma base de dados com uma chave desconhecida é recusada, e um registo marcado como verificado sem quaisquer dados é assinalado e não é exportado. `import --merge` acrescenta uma importação a uma base de dados existente sem nunca alterar um registo verificado.

---

> **Estado de segurança (safety) e de segurança informática:** este repositório está nos primeiros passos e não é um sistema de segurança (safety). Nada do que está escrito aqui substitui os limites, os bloqueios e a paragem de emergência da máquina e do seu controlador.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.1.0` |
| Maturidade | Estrutura inicial |
| Testes | 270 |
| Tecnologias | Rust, Python 3.10+ |
| Em hardware real | Ainda não executado em hardware |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura do repositório](#-estrutura-do-repositório) · [Projetos relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Verificações do repositório | 🟡 | A verificação do repositório, a das imagens e os 3 testes da base correm na CI e passam. |
| Testes | 🟡 | Os 270 testes do código Rust e os 3 da base são executados pela CI. Usam apenas dados feitos pelos próprios testes e os ficheiros pequenos de `examples/`. Incluem uma simulação com semente fixa dos programas que exportam uma lista de peças, com falhas injetadas e recuperação. |
| Hardware real | 🟠 | Não foi executado em nenhuma máquina nem placa: nada aqui foi experimentado em hardware. |
| Função planeada | 🟠 | Escrito: o registo com identidade exata, a proveniência de cada observação, os conflitos, o estado de confiança, a origem e a licença, a importação de uma lista de peças em CSV para um ficheiro JSON e as ligações aos símbolos e pegadas de um índice de bibliotecas. Por escrever: outros importadores, que pino vai para que pad e as folhas de dados. |
| Requisitos | 🟠 | Dos 40 requisitos, 33 estão implementados, 7 em protótipo e 0 planeados; nenhum está validado e tudo só correu com dados feitos pelos testes. |

## 🎯 Visão geral

* **O que existe:** uma biblioteca e uma linha de comandos, sem janela, que leem uma base de dados JSON de componentes, verificam-na (`check`), mostram um componente com todas as suas observações (`show`), listam os componentes (`list`) e só a exportam se cada registo anotar a licença dos seus dados (`export`); leem também uma lista de peças em CSV para um novo ficheiro de base (`import`, com `check-csv` para verificar apenas o ficheiro) e nunca substituem um ficheiro existente sem uma ordem explícita. Uma definição (`compare_values_numerically`, desligada por omissão) permite que duas fontes que escreveram o mesmo valor de duas formas (`3.3 V`, `3,3 V`, `3300 mV`) não contem como conflito. Um registo pode ser ligado a um símbolo ou a uma pegada do índice de bibliotecas da ferramenta de projeto (`link`) e as ligações são verificadas com um índice mais recente (`check-links`). **Planeado:** outros importadores e um tipo de tarefa do servidor. Uma exportação deixa de fora os designadores de referência, as ligações a bibliotecas e os nomes dos ficheiros importados, salvo se as definições disserem `export_keeps_design = yes`.

## 🧩 Papel no EH3D

EH3D-COMPONENT-INTELLIGENCE faz parte da família PHOENIX da EH3D Fabrication Suite. O que fará, o que ainda não fará, os seus requisitos e as suas relações com outros repositórios estão escritos na pasta `docs/`.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-COMPONENT-INTELLIGENCE: quem o usa, o que contém e de que depende" width="100%">
</p>

Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🚀 Início rápido

Precisa de Python 3.10 ou superior para as verificações e de uma cadeia de ferramentas Rust para o código. O repositório EH3D-COMMON tem de estar clonado ao lado deste: os crates partilhados são lidos de lá por caminho.

```bash
cargo build --release
cargo test
cargo run -- check <database.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Testes

O código tem 270 testes (`cargo test`) e a base tem 3 (`python -I -m unittest discover -s tools -p "test_*.py"`); todos passam num computador. A CI executa a verificação do repositório, a das imagens, os testes da base e, para o código Rust, a verificação do formato, o clippy com os avisos tratados como erros e os testes em Linux e Windows.

## 🏗️ Compilação e publicação

A versão vive no ficheiro `VERSION` e em `eh3d.project.json`, e cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila a biblioteca e o programa `eh3d-component-intelligence`; as versões são publicadas no GitHub.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-COMPONENT-INTELLIGENCE" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-COMPONENT-INTELLIGENCE/
├── docs/
│   ├── architecture.json structure.json         os dados das duas imagens
│   ├── SCOPE.md REQUIREMENTS.md                 o âmbito e o registo de requisitos com o teste de cada um
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relações com outros repositórios e modelo de ameaças
│   ├── DECISIONS.md STATUS.md                   decisões que se aplicam aqui e estado honesto
│   ├── NOT_YET.md RULES.md                      ideias para mais tarde e regras para escrever código
│   ├── CSV_FORMAT.md DATABASE_FORMAT.md         os formatos de ficheiro: o CSV a importar e a base JSON
│   └── adr/                                     os registos das decisões aceites
├── AGENTS.md                                    regras para quem altera o repositório
├── src/                                         a biblioteca e a linha de comandos
├── tests/                                       o teste que mantém verdadeiro o registo de requisitos
├── examples/                                    exemplos: CSV, definições e índice
├── Cargo.toml Cargo.lock deny.toml              pacote Rust e política das dependências
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── tools/                                       a verificação do repositório, os seus testes e as ferramentas das imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e do painel, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── VERSION                                      a versão do repositório
├── CHANGELOG.md                                 o que mudou em cada versão
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* Código inicial: só testado com dados dos próprios testes e com os ficheiros pequenos de `examples/`; o único formato de importação é a lista de peças em CSV, as ligações às bibliotecas só foram testadas com um índice de dois ficheiros escritos à mão, e o índice não diz que pino do símbolo vai para que pad.

**A seguir**

* Outros importadores, que pino do símbolo vai para que pad e as folhas de dados (ver `docs/NOT_YET.md`), e um ensaio com a lista de peças de um projeto real.

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): o mapa da suite, a sua arquitetura, as convenções e as verificações partilhadas
* Relações planeadas, ainda por construir (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB): ver [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentação

* [As convenções da suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.

## 🤝 Contribuir e comunidade

* Antes de um pull request, execute `python -I tools/ci_validate.py` e os testes da base: tudo tem de passar. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` com `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatórios: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
