<p align="center"><img src="app-icon.svg" width="112" alt="Logo de cbit"></p>

<h1 align="center">cbit</h1>

<p align="center"><a href="README.md">Read in English</a> · <a href="https://cbit-ide.vercel.app/">Sitio web</a></p>

Un entorno de desarrollo liviano para aprender C y C++. Para estudiantes y docentes de programación.
Libre y de código abierto.

![cbit con un proyecto de C abierto, en el tema oscuro Chalkboard](docs/screenshot.png)

- **Proyectos sin configurar nada:** un proyecto es una carpeta común. Se compilan todos los
  archivos `.c` y `.cpp` que tenga (C con gcc, C++ con g++, se pueden mezclar), y solo lo que
  cambió. Las opciones del compilador, los estándares, las bibliotecas y las carpetas de include se
  eligen en un diálogo.
- **Errores claros:** los errores y advertencias de gcc aparecen al lado de la línea que los causó,
  en una lista de Problemas o en un aviso.
- **Tu programa, como prefieras:** se ejecuta en su propia ventana de consola o en una pestaña
  Terminal debajo del código, donde un `printf` sin salto de línea aparece antes del `scanf`, como
  en una consola de verdad.
- **Ayuda mientras escribes** (con clangd): autocompletado, documentación de las funciones, errores
  en vivo e ir a la definición (F12).
- **Depurador** (gdb): puntos de interrupción, paso a paso, y las variables locales y la pila de
  llamadas en un panel.
- **Pensado para el aula:** fuentes que distinguen `l`, `1` e `I` y se leen bien en un proyector,
  un modo presentación (F10) que agranda todo, un tema oscuro "Chalkboard" (pizarrón) y uno claro
  "Notebook" (cuaderno), en español e inglés.
- **Trabajos prácticos de ida y vuelta:** exporta un proyecto como `.zip` para entregarlo, abre
  archivos `.zip` y proyectos de Code::Blocks (los mantiene al día, así siguen compilando en
  Code::Blocks), y enlaza los `.o`/`.a` precompilados que da un
  docente.
- **Se actualiza solo:** cbit avisa cuando hay una versión nueva y la instala si aceptas.
- **En Windows viene todo incluido:** el instalador trae GCC (C y C++) y clangd.
- **Tu compilador, si prefieres otro:** cbit usa el recomendado sin que hagas nada, y en Preferencias
  lista cualquier otro gcc o clang de la computadora (MinGW, MSYS2…) para elegirlo.

## Capturas

![El tema claro Notebook](docs/screenshots/notebook.png)

![Un error al lado de la línea que lo causó, y la lista de Problemas](docs/screenshots/errors.png)

![Un programa ejecutándose en la pestaña Terminal dentro de cbit](docs/screenshots/terminal.png)

![Opciones del proyecto: advertencias, estándar del lenguaje, bibliotecas y carpetas de include](docs/screenshots/project-settings.png)

## Descarga

Descarga la última versión desde [Releases](../../releases).

| Sistema | Archivo | Notas |
| --- | --- | --- |
| Windows 10/11 de 64 bits (recomendado) | `cbit_*_x64-setup.exe` | Incluye GCC y clangd. |
| Windows 10/11 de 32 bits | `cbit_*_x86-setup.exe` | Incluye GCC; sin clangd (no hay versión oficial de 32 bits). |
| Linux | `.deb`, `.rpm` o `.AppImage` | Usa el `gcc` del sistema (y `g++` para C++); instala `clangd` para tener autocompletado. |
| macOS 11 o posterior | `.dmg` | Usa el compilador de Apple: ejecuta `xcode-select --install` una vez. Todavía no se probó en una Mac. |

Los instaladores todavía no están firmados, así que la primera vez:

- **Windows** puede mostrar "Windows protegió su PC": elige *Más información* y después
  *Ejecutar de todas formas*.
- **macOS** puede decir que no se puede abrir cbit: abre *Configuración del Sistema → Privacidad y
  seguridad* y elige *Abrir igualmente*.

## Compilar desde el código fuente

Necesitas [Node.js](https://nodejs.org) 22, [Rust](https://rustup.rs) y los
[requisitos de Tauri](https://tauri.app/start/prerequisites/) para tu sistema.

```sh
npm ci
npm run tauri dev      # ejecutar en modo desarrollo
npm run tauri build    # armar un instalador para este sistema
```

Para un instalador de Windows con el compilador incluido, primero ejecuta `npm run toolchain x64`
(o `x86`), que descarga [w64devkit](https://github.com/skeeto/w64devkit) y
[clangd](https://clangd.llvm.org) y necesita [7-Zip](https://www.7-zip.org). Al subir un tag `v*`,
GitHub Actions arma todas las plataformas (`.github/workflows/release.yml`); el texto del release
sale de la sección de esa versión en [CHANGELOG.md](CHANGELOG.md), que también es lo que cbit
muestra al ofrecer la actualización.

## Licencia

cbit tiene [licencia MIT](LICENSE). El instalador de Windows también incluye GCC y otras
herramientas con sus propias licencias; ver [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
