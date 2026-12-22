# Modo examen (experimental)

El modo examen convierte a cbit en un entorno para rendir: el alumno solo ve el proyecto del
examen, cbit cierra los demás programas (en Windows) y al terminar queda un `.zip` con el código y
un registro cifrado de lo que pasó. Solo se activa con un archivo `.cbitexam` y siempre después de
que el alumno aprieta **Empezar examen**.

> Es una función nueva y todavía se está probando en laboratorios. Haz una prueba completa en una
> computadora del laboratorio antes de usarla en un examen.

## Qué protege y qué no

cbit corre en la computadora del alumno y su código es abierto: nada de lo que guarda ahí es
secreto. El modo examen sirve para:

- encerrar al alumno en el proyecto y cerrar lo que abra, sin pelear con antivirus como HP Wolf;
- dejar constancia de lo que pasó (programas cerrados, compilaciones con una copia del código,
  cierres y reaperturas de cbit, archivos cambiados mientras cbit estaba cerrado);
- probar que la entrega no cambió **después** de terminar.

No impide que el programa del alumno lea archivos de otras carpetas, ni prueba por sí solo que
nada cambió **durante** el examen. Lo que no se puede falsificar está afuera de esa computadora: tu
copia original del `.cbitexam`, el horario del examen, la hora en que llegó la entrega al campus y
el aula.

## Recorrido

```mermaid
flowchart TD
    subgraph Docente
        P["Preferencias → Exámenes → Preparar examen"] --> F[".cbitexam + frase"]
        F --> C["Copiar la carpeta a cada computadora"]
    end
    subgraph Alumno
        C --> S["Abre cbit: pantalla de inicio"]
        S -->|Salir| Q["Queda anotado en el registro"]
        S -->|Empezar examen| E["Examen: solo el proyecto,<br/>se cierran los demás programas"]
        E -->|cbit se cierra o se reinicia la PC| S
        E -->|Terminar examen| Z["DNI_Apellido_Nombre.zip<br/>en el Escritorio + código"]
    end
    subgraph Corrección
        Z --> R["Preferencias → Exámenes → Corregir entregas<br/>.cbitexam original + zips + frase + carpeta"]
        R --> V["Panel de corrección: ✔/✘ y registro de cada alumno,<br/>su proyecto abierto, nota y comentario"]
    end
```

## 1. Preparar el examen

1. Arma el proyecto con el que empiezan los alumnos (un proyecto de cbit común, con su `.cbit`).
   Si hay consigna o material, ponlo dentro del proyecto (por ejemplo en una carpeta `material/`):
   cbit abre en una pestaña los PDF, los Markdown (`.md`) y las imágenes, sin salir del examen.
2. En cbit: **Preferencias → Exámenes → Preparar examen…**
3. Elige la carpeta del proyecto y completa título, horario, el nombre del campo de identificación
   (por ejemplo "DNI" o "Legajo"), cómo se entrega y si se muestra el código de entrega. El
   horario se elige con el día (en un calendario) y las horas de inicio y fin.
4. **Crear examen** guarda `<título>.cbitexam` junto a la carpeta del proyecto y muestra una
   **frase** de cinco palabras, como `cobre lápiz ruina trucha vapor` (no importan las mayúsculas
   ni los acentos). Anótala: sin ella no se pueden leer los registros y cbit
   no la guarda en ningún lado.
5. Guarda una copia del `.cbitexam` para ti. Al revisar, cada entrega se compara contra ella.

Para probarlo, abre el `.cbitexam` con **Abrir** en una **copia** de la carpeta: la prueba deja
el registro en el proyecto (en la carpeta oculta `.cbit-exam`). En la pantalla de inicio,
Salir vuelve a cbit sin anotar nada.

Para escribirlo a mano hay una plantilla en [`exam-template.cbitexam`](exam-template.cbitexam),
pero la clave pública (`public_key`) siempre la genera cbit.

### "Otros programas"

| Valor | Qué hace (solo en Windows) |
|---|---|
| Cerrarlos (`close`) | Cierra las ventanas de otros programas como si el alumno apretara la ✕. Si a los 5 s siguen con ventanas abiertas, los cierra a la fuerza. Pita y lo anota. |
| Solo anotarlos (`simulate`) | No cierra nada: anota lo que habría cerrado. Sirve para probar un laboratorio nuevo. |
| No hacer nada (`off`) | Ni cierra ni anota. |

Lo que se cierra son **ventanas**: los programas en segundo plano sin ventana (servicios, el motor
del antivirus) no se tocan. Nunca se cierran:

- Windows: el escritorio, la barra de tareas, el menú Inicio, la búsqueda, el teclado en pantalla
  y los avisos del sistema.
- Las herramientas de accesibilidad: Narrador, Lupa y teclado en pantalla.
- Los avisos y paneles del antivirus, si está instalado en Archivos de programa: Windows Defender,
  HP Wolf / Sure Click, Avast, AVG, Bitdefender, ESET, Kaspersky, Malwarebytes, McAfee, Norton,
  Symantec, Sophos, Trend Micro, Panda, CrowdStrike y SentinelOne.
- Lo que arranca cbit: el compilador, el depurador y la consola del programa del alumno.

Si el laboratorio usa otro programa que no debe cerrarse, conviene probar antes con "Solo
anotarlos" y revisar una entrega de prueba: lo que aparece como "Se habría cerrado" es lo que se
cerraría. Un programa abierto como administrador no se puede cerrar desde cbit; queda anotado como
"No se pudo cerrar" y se ve al revisar.

## 2. Copiar a las computadoras

La carpeta que se copia a cada computadora queda así:

```
Examen/
├── cbit/                     ← cbit portable (cbit.exe + compilador)
├── Primer parcial.cbitexam
└── parcial1/                 ← el proyecto
    ├── parcial1.cbit
    └── main.c
```

Para la carpeta `cbit/`, descarga `cbit_<versión>_x64-portable.zip` (o `x86` en computadoras de
32 bits) de la [página de descargas](https://github.com/alexxe1/cbit/releases/latest),
descomprímelo y cámbiale el nombre a la carpeta. Trae su propio compilador: no hace falta instalar
nada en las computadoras del laboratorio.

El `.cbitexam` también puede ir dentro de la carpeta del proyecto. cbit lo busca en su propia
carpeta, en la de arriba y en las carpetas que hay ahí (tiene que haber uno solo).
Con cbit instalado, también se abre con doble clic sobre el `.cbitexam`.
También se le puede pasar la ruta del `.cbitexam` como argumento (`cbit.exe "Primer parcial.cbitexam"`).

Da igual por dónde entre el alumno (el `cbit.exe` portable, el `.cbitexam` o el `.cbit` del
proyecto, con un cbit instalado en la computadora): desde una hora antes del inicio hasta el final,
y mientras haya un examen empezado y no entregado, el proyecto solo se abre como examen, con su
pantalla de inicio. Días antes, tú puedes abrir el proyecto normalmente para prepararlo. El registro
anota qué cbit se usó (versión y ubicación); si en un mismo examen se usó más de uno, aparece un
aviso al corregir.

Si la misma computadora se usa en varios turnos, copia la carpeta de nuevo para cada turno: cbit
avisa si el examen ya se terminó ahí, pero no lo bloquea.

## 3. Durante el examen

- Antes del horario de inicio, el botón espera. Después del final, solo se puede empezar con
  **Empezar fuera de horario**, pensado para un alumno que llegó tarde con tu permiso: tiene la
  misma duración que el resto, contada desde que empieza, y al revisar aparece como "Empezó fuera de
  horario".
- Un reloj arriba muestra el tiempo que queda (amarillo a los 15 minutos, rojo a los 5). El alumno
  lo puede ocultar.
- Al empezar: se vacía el portapapeles, se abre el proyecto y desaparecen Abrir, los recientes,
  "Mostrar en carpeta", los enlaces y las actualizaciones. El programa corre en la terminal
  integrada.
- Si cbit se cierra o se reinicia la computadora, al abrirlo de nuevo ofrece **Continuar examen** y
  anota qué archivos cambiaron mientras estaba cerrado.
- **Terminar examen** pide la identificación, apellido y nombre, y una nota opcional para el
  profesor (por ejemplo "empecé tarde, lo acordamos en clase"): va dentro del registro, no se puede
  cambiar después y aparece al revisar. Hay que mantener apretado el botón de entregar para evitar
  un clic sin querer. Crea
  `DNI_Apellido_Nombre.zip` en el Escritorio (o en la carpeta del examen si no hay Escritorio). El
  zip tiene el proyecto, el `.cbitexam` y el registro `exam.cbitlog`.
- Lo que cbit guarda para sí (el registro y el estado) va en la carpeta `.cbit-exam` dentro del
  proyecto, que no aparece en el árbol.

### El código de entrega

Al terminar aparece un código como `N2JB-9ERB-02AB`, que resume todo lo entregado. Sirve si el
alumno se lleva el zip y lo entrega más tarde: anótalo en la planilla y al revisar vas a ver si el
zip cambió. Si el zip se sube a un campus que guarda la hora y no deja reemplazarlo, el código
sobra. Para ocultarlo: `show_code = false`.

## 4. Corregir las entregas

En cbit: **Preferencias → Exámenes → Corregir entregas…** Elige tu `.cbitexam` original (no hace
falta tener la carpeta del proyecto al lado), los zips (o la carpeta donde están), escribe la frase
y elige una carpeta donde descomprimirlas. cbit entra directo al modo corrección (más abajo). Para
cada alumno vas a ver:

- **Archivo del examen**: el `.cbitexam` de la entrega es igual al tuyo.
- **Registro**: no falta ni se cambió ninguna línea.
- **Archivos**: el código es el mismo que tenía al terminar.
- El código de entrega, la hora de inicio y fin, cuántos programas se cerraron y cuántas veces
  compiló. Al desplegarlo aparece el registro completo, con el código de cada compilación.

Debajo, en rojo y sin desplegar nada, van los avisos: archivos cambiados mientras cbit estaba
cerrado, un inicio fuera de horario, un examen que ya se había terminado en esa computadora (el
alumno volvió a empezar y entregó de nuevo), cuántos minutos después de la hora de fin terminó, un
zip que se descomprimió y se volvió a armar, y un nombre de zip que no coincide con los datos que se
escribieron al terminar. Si diste tiempo extra, los minutos de más te dicen quién entró en él. Las
líneas de un alumno anterior en la misma computadora aparecen atenuadas.

### El modo corrección

Cada entrega se descomprime en su propia carpeta. A la derecha aparece el panel de corrección: la lista de alumnos (con ✘ si algo
falló o conviene mirarlo), y para el elegido su proyecto abierto en cbit para leerlo, compilarlo y
ejecutarlo, su informe, la nota, un comentario y la casilla **Corregido**. Si un archivo cambió
mientras cbit estaba cerrado, **Ver los cambios** muestra las líneas agregadas y quitadas. Una
entrega agregada por error se puede **excluir**: queda tachada, no se cuenta ni se exporta al CSV, y
sus archivos siguen en el disco. Abrir otro proyecto pregunta antes, porque sale del modo corrección.

Todo se guarda solo en un archivo `.cbitgrade` dentro de esa carpeta. Para seguir otro día:
**Preferencias → Exámenes → Seguir corrigiendo…**, o abrir el `.cbitgrade` con Abrir. No vuelve a
pedir la frase: el informe quedó guardado en el archivo. **Exportar a CSV** deja una planilla con
la identificación, el nombre, la nota y el comentario de cada alumno junto al `.cbitgrade`.

Compilar y ejecutar el proyecto de un alumno es correr su programa en tu computadora: si sospechas
de una entrega, lee el código antes.

### Finales que se defienden en la misma computadora

Si los alumnos entregan por el campus y después defienden en la misma PC, escribe la frase en esa
computadora recién cuando **todos** hayan entregado. La frase solo sirve para ese examen y el campus
ya congeló los zips. Si la entrega no es por un campus, revisa en tu computadora o anota antes el
código de entrega.

## Límites conocidos

- El vigilante de programas solo funciona en Windows. En Linux y macOS se aplica el encierro dentro
  de cbit, pero no se cierran otros programas.
- Alguien que tenga la clave pública y tiempo puede fabricar un registro falso entero antes de
  entregar. Borrar o editar líneas sí queda a la vista.
- Leer archivos fuera de la carpeta desde el programa del alumno (`fopen`) no se puede impedir ni
  registrar sin permisos de administrador. Las copias del código en cada compilación quedan en el
  registro aunque después lo borre.
