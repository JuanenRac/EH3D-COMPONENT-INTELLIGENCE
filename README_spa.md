<!-- =============================================================================
EH3D-COMPONENT-INTELLIGENCE
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_COMPONENT_INTELLIGENCE_BANNER.svg" alt="EH3D-COMPONENT-INTELLIGENCE banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-COMPONENT-INTELLIGENCE

<p align="center"><a href="README.md">🇺🇸 English</a> | 🇪🇸 <b>Español</b> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-COMPONENT-INTELLIGENCE: una base de datos técnica de componentes electrónicos en la que cada valor dice de dónde viene. Código inicial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-270-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Comprobación de honestidad - lo que se ejecuta hoy:** una biblioteca de Rust y una línea de comandos que importan una lista de piezas desde un archivo CSV a una base de datos JSON guardada como archivo junto al proyecto (`import`, `check-csv`, `list`) y que encuentran lo que está mal en una base: identidades duplicadas, observaciones sin fuente, fuentes que discrepan, registros marcados como verificados con algo pendiente y registros sin origen o licencia registrados; se niegan a exportar datos sin licencia y nunca sustituyen un archivo existente sin una orden explícita. Todo se ha probado solo con datos hechos por sus propias pruebas y con los archivos pequeños de `examples/`. Un registro puede apuntar a los símbolos y huellas de bibliotecas EAGLE y KiCad existentes, a través del índice que escribe `phoenix libindex` (`link`, `check-links`, en ocho idiomas): muestran lo que falta, lo que ha cambiado y si hay más pines que pads. Lo que no existe: otros formatos de importación (solo el CSV de `docs/CSV_FORMAT.md`) y la comprobación de qué pin va a qué pad. Una base de datos con una clave que no conoce se rechaza, y un registro marcado como verificado sin ningún dato se señala y no se exporta. `import --merge` añade una importación a una base de datos existente sin cambiar nunca un registro verificado.

---

> **Estado de seguridad (safety) y de seguridad informática:** este repositorio está en sus primeros pasos y no es un sistema de seguridad (safety). Nada de lo escrito aquí sustituye los límites, los enclavamientos y la parada de emergencia de la máquina y de su controlador.

## 📋 De un vistazo

| | |
|---|---|
| Versión | `0.1.1` |
| Madurez | Andamiaje |
| Pruebas | 270 |
| Pila tecnológica | Rust, Python 3.10+ |
| En hardware real | Aún no se ha ejecutado en hardware |

**Ir a:** [Resumen](#-resumen) · [Arquitectura](#-arquitectura) · [Inicio rápido](#-inicio-rápido) · [Pruebas](#-pruebas) · [Estructura del repositorio](#-estructura-del-repositorio) · [Proyectos relacionados](#-proyectos-relacionados)

## 🚦 Estado del proyecto

Cada línea es una parte de este repositorio y la luz dice hasta dónde llega hoy. Se escribe con lo que el repositorio puede demostrar (pruebas, compilaciones, ejecuciones), no con lo previsto.

🟢 Hecho y verificado · 🟡 Funciona, con límites conocidos · 🟠 Hecho a medias o sin verificar · 🔴 Sin hacer o sin funcionar

| Área | Estado | Qué significa aquí |
|---|---|---|
| Comprobaciones del repositorio | 🟡 | La comprobación del repositorio, la de las imágenes y las 3 pruebas de la base se ejecutan en el CI y pasan. |
| Pruebas | 🟡 | Las 270 pruebas del código Rust y las 3 de la base las ejecuta el CI. Usan solo datos hechos por las propias pruebas y los archivos pequeños de `examples/`. Incluyen una simulación con semilla fija de los programas que exportan una lista de piezas, con fallos inyectados y recuperación. |
| Hardware real | 🟠 | No se ha ejecutado en ninguna máquina ni placa: nada de aquí se ha probado en hardware. |
| Función planificada | 🟠 | Escrito: el registro con identidad exacta, la procedencia de cada observación, los conflictos, el estado de confianza, el origen y la licencia, la importación de una lista de piezas en CSV a un archivo JSON y los enlaces con los símbolos y huellas de un índice de bibliotecas. Sin escribir: otros importadores, qué pin va a qué pad y las hojas de datos. |
| Requisitos | 🟠 | De los 40 requisitos, 33 están implementados, 7 en prototipo y 0 planificados; ninguno está validado y todo solo se ha ejecutado con datos hechos por las pruebas. |

## 🎯 Resumen

* **Lo que existe:** una biblioteca y una línea de comandos, sin ventana, que leen una base de datos JSON de componentes, la comprueban (`check`), muestran un componente con todas sus observaciones (`show`), listan los componentes (`list`) y solo la exportan si cada registro anota la licencia de sus datos (`export`); también leen una lista de piezas en CSV a un archivo de base nuevo (`import`, con `check-csv` para comprobar solo el archivo) y nunca sustituyen un archivo existente sin una orden explícita. Un ajuste (`compare_values_numerically`, apagado por defecto) permite que dos fuentes que escribieron el mismo valor de dos formas (`3.3 V`, `3,3 V`, `3300 mV`) no cuenten como conflicto. Un registro se puede enlazar con un símbolo o una huella del índice de bibliotecas de la herramienta de diseño (`link`) y los enlaces se comprueban contra un índice más nuevo (`check-links`). **Previsto:** otros importadores y un tipo de tarea del servidor. La exportación deja fuera los designadores de referencia, los enlaces a librerías y los nombres de los archivos importados salvo que los ajustes digan `export_keeps_design = yes`.

## 🧩 Papel en EH3D

EH3D-COMPONENT-INTELLIGENCE forma parte de la familia PHOENIX de la EH3D Fabrication Suite. Lo que hará, lo que todavía no hará, sus requisitos y sus relaciones con otros repositorios están escritos en la carpeta `docs/`.

## 🏛️ Arquitectura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitectura de EH3D-COMPONENT-INTELLIGENCE: quién lo usa, qué contiene y de qué depende" width="100%">
</p>

Cómo encajan las partes de este repositorio: quién lo usa, qué contiene y de qué depende. La imagen se dibuja desde `docs/architecture.json` y se comprueba contra el código.

## 🚀 Inicio rápido

Necesitas Python 3.10 o superior para las comprobaciones y una cadena de herramientas de Rust para el código. El repositorio EH3D-COMMON debe estar clonado junto a este: las bibliotecas compartidas se toman de él por ruta.

```bash
cargo build --release
cargo test
cargo run -- check <database.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Pruebas

El código tiene 270 pruebas (`cargo test`) y la base tiene 3 (`python -I -m unittest discover -s tools -p "test_*.py"`); todas pasan en un ordenador. El CI ejecuta la comprobación del repositorio, la de las imágenes, las pruebas de la base y, para el código Rust, la comprobación de formato, clippy con las advertencias como errores y las pruebas en Linux y Windows.

## 🏗️ Compilación y publicación

La versión vive en el archivo `VERSION` y en `eh3d.project.json`, y cada versión tiene su entrada en [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la biblioteca y el programa `eh3d-component-intelligence`; las versiones se publican en GitHub.

## 📂 Estructura del repositorio

<p align="center">
  <img src="images/repository-structure.svg" alt="Estructura del repositorio EH3D-COMPONENT-INTELLIGENCE" width="100%">
</p>

<details>
<summary>Versión en texto del árbol</summary>

```text
EH3D-COMPONENT-INTELLIGENCE/
├── docs/
│   ├── architecture.json structure.json         los datos de las dos imágenes
│   ├── SCOPE.md REQUIREMENTS.md                 el alcance y el registro de requisitos con la prueba de cada uno
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relaciones con otros repositorios y modelo de amenazas
│   ├── DECISIONS.md STATUS.md                   decisiones que se aplican aquí y estado honesto
│   ├── NOT_YET.md RULES.md                      ideas para más adelante y reglas para escribir código
│   ├── CSV_FORMAT.md DATABASE_FORMAT.md         los formatos de archivo: el CSV a importar y la base JSON
│   └── adr/                                     los registros de decisiones aceptadas
├── AGENTS.md                                    reglas para quien cambia el repositorio
├── src/                                         la biblioteca y la línea de comandos
├── tests/                                       la prueba que mantiene verdadero el registro de requisitos
├── examples/                                    CSV, ajustes e índice de ejemplo
├── Cargo.toml Cargo.lock deny.toml              paquete de Rust y política de dependencias
├── rust-toolchain.toml                          la toolchain de Rust fijada
├── tools/                                       la comprobación del repositorio, sus pruebas y las herramientas de las imágenes
├── images/                                      banner y las imágenes de Arquitectura y Estructura del repositorio
├── .github/                                     flujos de CI y del panel, plantillas de issues y pull requests
├── eh3d.project.json                            manifiesto: versión, rol, madurez y comando de compilación
├── VERSION                                      la versión del repositorio
├── CHANGELOG.md                                 qué cambió en cada versión
├── SECURITY.md SUPPORT.md                       cómo informar de una vulnerabilidad y dónde preguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   cómo contribuir, el código de conducta y la licencia
```

</details>

## 🗺️ Hoja de ruta y límites conocidos

**Límites conocidos hoy**

* Código inicial: solo probado con datos de sus propias pruebas y con los archivos pequeños de `examples/`; el único formato de importación es la lista de piezas en CSV, los enlaces con bibliotecas solo se han probado con un índice de dos archivos escritos a mano, y el índice no dice qué pin del símbolo va a qué pad.

**Siguiente**

* Otros importadores, qué pin del símbolo va a qué pad y las hojas de datos (véase `docs/NOT_YET.md`), y una prueba con la lista de piezas de un proyecto real.

## 🌍 Idiomas

El README y los textos existen en inglés, español, francés, italiano, alemán, chino, japonés y portugués de Portugal.

## 🔗 Proyectos relacionados

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): el mapa de la suite, su arquitectura, las convenciones y las comprobaciones compartidas
* Relaciones planificadas, aún sin construir (EH3D-COMMON, EH3D-PHOENIX-PCB, EH3D-DESIGN-VERIFIER, EH3D-THERMAL-LAB): véase [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentación

* [Las convenciones de la suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registro de cambios](CHANGELOG.md)
* [Alcance](docs/SCOPE.md): para qué sirve el programa, qué no hará y qué no decide nunca.
* [Requisitos](docs/REQUIREMENTS.md): el registro de capacidades, el estado de cada una y la prueba que la muestra.
* [Estado](docs/STATUS.md): qué existe, qué falta y qué sigue abierto.
* [Todavía no](docs/NOT_YET.md): buenas ideas que quedan fuera de esta versión.
* [Reglas para cambiar el repositorio](AGENTS.md): las reglas para quien cambie el repositorio.

## 🤝 Contribuir y comunidad

* Antes de una pull request ejecuta `python -I tools/ci_validate.py` y las pruebas de la base: todo debe pasar. Consulta [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).
* El README existe en ocho idiomas: un cambio en el texto se hace en los ocho archivos, y las dos imágenes se dibujan a partir de `docs/architecture.json` y `docs/structure.json` con `tools/make_architecture.py` y `tools/make_structure.py`.
* Informa de una vulnerabilidad en privado: [SECURITY.md](SECURITY.md). Preguntas, ideas e informes: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCIA

Software: GPL-3.0-or-later. Véase [LICENSE](LICENSE). Los diseños de hardware de la suite usan CERN OHL-S.
