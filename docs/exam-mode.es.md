# Modo examen de cbit: guía para docentes

El modo examen permite tomar un examen de programación en C o C++ con cbit. Durante el examen, el
alumno solo puede trabajar en el proyecto que preparó el docente y, en Windows, cbit cierra los
demás programas que se abran. Al terminar, cbit genera un archivo `.zip` con el código del alumno y
un registro cifrado de lo ocurrido.

El modo examen solo se activa al abrir un archivo `.cbitexam`, y el examen no comienza hasta que el
alumno presiona **Empezar examen**.

> El modo examen es experimental: todavía se está probando en laboratorios. Se recomienda hacer
> una prueba completa en una computadora del laboratorio antes de usarlo en un examen.

## Índice

1. [Alcance](#alcance)
2. [Recorrido general](#recorrido-general)
3. [Preparar el examen](#preparar-el-examen)
4. [Copiar el examen a las computadoras](#copiar-el-examen-a-las-computadoras)
5. [Durante el examen](#durante-el-examen)
6. [Corregir las entregas](#corregir-las-entregas)
7. [Límites conocidos](#límites-conocidos)
8. [Preguntas frecuentes](#preguntas-frecuentes)

## Alcance

cbit se ejecuta en la computadora del alumno y su código es abierto, por lo que nada de lo que
guarda en esa computadora puede considerarse secreto. Con esa limitación, el modo examen permite:

- Mantener al alumno dentro del proyecto y cerrar los programas que abra, sin entrar en conflicto
  con el antivirus de la computadora.
- Dejar constancia de lo que pasó durante el examen: programas cerrados, compilaciones (cada una
  con una copia del código), cierres y reaperturas de cbit y archivos modificados mientras cbit
  estaba cerrado.
- Comprobar que la entrega no se modificó **después** de terminar el examen.

El modo examen no impide que el programa del alumno lea archivos de otras carpetas, y por sí solo
no prueba que nada se haya modificado **durante** el examen. Las referencias que no se pueden
falsificar están fuera de la computadora del alumno: la copia original del `.cbitexam` que conserva
el docente, el horario del examen, la hora en que la entrega llegó al campus virtual y la
supervisión en el aula.

## Recorrido general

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

## Preparar el examen

1. Armar el proyecto con el que comienzan los alumnos. Es un proyecto común de cbit, con su archivo
   `.cbit`. La consigna y el material de consulta pueden ir dentro del proyecto, por ejemplo en una
   carpeta `material/`. cbit abre los PDF, los archivos Markdown (`.md`) y las imágenes en una
   pestaña, sin salir del examen.
2. En cbit, abrir **Preferencias → Exámenes → Preparar examen…**
3. Elegir la carpeta del proyecto y completar el título, el día y el horario, el nombre del campo de
   identificación (por ejemplo "DNI" o "Legajo"), las indicaciones para entregar y si se muestra el
   código de entrega.
4. **Crear examen** guarda el archivo `<título>.cbitexam` junto a la carpeta del proyecto y muestra
   una **frase** de cinco palabras, como `cobre lápiz ruina trucha vapor`. Las mayúsculas y los
   acentos no importan. La frase debe anotarse: cbit no la guarda en ningún lugar y sin ella no se
   pueden leer los registros.
5. Guardar una copia del `.cbitexam`. Al corregir, cada entrega se compara con esa copia.

Para probar el examen, se puede abrir el `.cbitexam` con **Abrir** sobre una **copia** de la
carpeta, porque la prueba deja el registro dentro del proyecto (en la carpeta oculta `.cbit-exam`).
En la pantalla de inicio, **Salir** vuelve a cbit sin anotar nada.

También es posible escribir el `.cbitexam` a mano a partir de la plantilla
[`exam-template.cbitexam`](exam-template.cbitexam). La clave pública (`public_key`) siempre debe
generarla cbit.

### Otros programas

La opción "Otros programas" define qué hace cbit con los demás programas abiertos. Solo tiene efecto
en Windows.

| Valor | Comportamiento |
|---|---|
| Cerrarlos (`close`) | Cierra las ventanas de los demás programas como si el alumno presionara la ✕. Si después de 5 segundos el programa sigue con ventanas abiertas, lo cierra a la fuerza. Emite un sonido y lo anota en el registro. |
| Solo anotarlos (`simulate`) | No cierra nada y anota lo que habría cerrado. Sirve para probar un laboratorio nuevo. |
| No hacer nada (`off`) | No cierra ni anota. |

cbit cierra **ventanas**. Los programas sin ventana, como los servicios o el motor del antivirus, no
se modifican. Nunca se cierran:

- Los componentes de Windows: el escritorio, la barra de tareas, el menú Inicio, la búsqueda y los
  avisos del sistema.
- Las herramientas de accesibilidad: Narrador, Lupa y teclado en pantalla.
- Los avisos y paneles de los antivirus instalados en Archivos de programa: Windows Defender,
  HP Wolf Security (Sure Click), Avast, AVG, Bitdefender, ESET, Kaspersky, Malwarebytes, McAfee,
  Norton, Symantec, Sophos, Trend Micro, Panda, CrowdStrike y SentinelOne.
- Los programas que inicia cbit: el compilador, el depurador y la consola del programa del alumno.

Si el laboratorio usa otro programa que no debe cerrarse, conviene hacer antes una prueba con "Solo
anotarlos" y revisar esa entrega: lo que aparece como "Se habría cerrado" es lo que cbit cerraría.
Un programa abierto como administrador no se puede cerrar desde cbit. En ese caso queda anotado como
"No se pudo cerrar" y se ve al corregir.

## Copiar el examen a las computadoras

La carpeta que se copia a cada computadora tiene esta forma:

```
Examen/
├── cbit/                     ← cbit portable (cbit.exe + compilador)
├── Primer parcial.cbitexam
└── parcial1/                 ← el proyecto
    ├── parcial1.cbit
    └── main.c
```

La carpeta `cbit/` sale del archivo `cbit_<versión>_x64-portable.zip` (o `x86` para computadoras de
32 bits) de la [página de descargas](https://github.com/alexxe1/cbit/releases/latest). Hay que
descomprimirlo y cambiar el nombre de la carpeta. La versión portable incluye su propio compilador,
así que no es necesario instalar nada en las computadoras del laboratorio.

El `.cbitexam` también puede ir dentro de la carpeta del proyecto. cbit lo busca en su propia
carpeta, en la carpeta superior y en las subcarpetas de esta, y debe encontrar uno solo. Si cbit está
instalado, el examen también se abre con doble clic sobre el `.cbitexam`. Otra opción es pasar la
ruta como argumento: `cbit.exe "Primer parcial.cbitexam"`.

Desde una hora antes del inicio hasta el final, y mientras haya un examen empezado y no entregado,
el proyecto solo se abre como examen, con su pantalla de inicio. Esto vale para cualquier forma de
entrar: el `cbit.exe` portable, el `.cbitexam` o el `.cbit` del proyecto con un cbit instalado. Unos
días antes, el docente puede abrir el proyecto con normalidad para prepararlo. El registro anota qué
cbit se usó (versión y ubicación), y si en un mismo examen se usó más de uno, aparece un aviso al
corregir.

Si la misma computadora se usa en varios turnos, hay que copiar la carpeta de nuevo para cada turno.
cbit avisa si el examen ya se terminó en esa computadora, pero no lo bloquea.

## Durante el examen

Antes del horario de inicio, el botón **Empezar examen** permanece en espera. Después del final,
solo se puede comenzar con **Empezar fuera de horario**, pensado para un alumno que llegó tarde con
autorización del docente. Ese alumno tiene la misma duración que el resto, contada desde que empieza,
y al corregir aparece como "Empezó fuera de horario".

Al empezar el examen, cbit vacía el portapapeles y abre el proyecto. Desaparecen las opciones Abrir,
los proyectos recientes, "Mostrar en carpeta", los enlaces y las actualizaciones. El programa del
alumno se ejecuta en la terminal integrada de cbit.

Un reloj en la parte superior muestra el tiempo restante. Se pone amarillo cuando quedan 15 minutos y
rojo cuando quedan 5. El alumno puede ocultarlo.

Si cbit se cierra o la computadora se reinicia, al abrir cbit de nuevo aparece **Continuar examen**.
El registro anota qué archivos cambiaron mientras cbit estaba cerrado.

**Terminar examen** pide la identificación, el apellido y el nombre del alumno, y una nota opcional
para el docente (por ejemplo, "empecé tarde, con autorización"). La nota queda dentro del registro,
no se puede cambiar después y aparece al corregir. Para evitar entregas accidentales, el botón de
entrega debe mantenerse presionado. Al entregar, cbit crea `DNI_Apellido_Nombre.zip` en el
Escritorio, o en la carpeta del examen si no hay Escritorio. El archivo contiene el proyecto, el
`.cbitexam` y el registro `exam.cbitlog`.

El registro y el estado del examen se guardan en la carpeta `.cbit-exam`, dentro del proyecto. Esa
carpeta no aparece en el árbol de archivos de cbit.

### El código de entrega

Al terminar aparece un código como `N2JB-9ERB-02AB`, que resume todo lo entregado. Es útil cuando el
alumno se lleva el archivo y lo entrega más tarde: el docente anota el código al finalizar el examen
y, al corregir, puede comprobar si el archivo cambió. Si la entrega se sube a un campus virtual que
registra la hora y no permite reemplazar archivos, el código no es necesario. Para ocultarlo se
usa `show_code = false`.

## Corregir las entregas

En cbit, abrir **Preferencias → Exámenes → Corregir entregas…** y elegir:

1. El `.cbitexam` original (no hace falta tener la carpeta del proyecto al lado).
2. Los archivos `.zip` de las entregas, o la carpeta que los contiene.
3. La frase del examen.
4. Una carpeta donde descomprimir las entregas.

cbit pasa entonces al modo corrección. Para cada alumno se informa:

- Si el `.cbitexam` de la entrega es igual al original (**Archivo del examen**).
- Si falta o se modificó alguna línea del registro (**Registro**).
- Si el código es el mismo que tenía al terminar (**Archivos**).
- El código de entrega, la hora de inicio y de fin, cuántos programas se cerraron y cuántas veces
  compiló.

Al desplegar el informe aparece el registro completo, con el código de cada compilación.

Debajo, en rojo, se muestran los avisos: archivos modificados mientras cbit estaba cerrado, un
inicio fuera de horario, un examen que ya se había terminado en esa computadora (el alumno empezó de
nuevo y volvió a entregar), los minutos transcurridos después de la hora de fin, un archivo que se
descomprimió y se volvió a armar, y un nombre de archivo que no coincide con los datos escritos al
terminar. Si se otorgó tiempo extra, los minutos posteriores a la hora de fin indican quién lo usó.
Las líneas de un alumno anterior en la misma computadora aparecen atenuadas.

### El modo corrección

Cada entrega se descomprime en su propia carpeta. A la derecha aparece el panel de corrección con la
lista de alumnos, marcados con ✘ si algo falló o conviene revisarlo. Al elegir un alumno, su proyecto
se abre en cbit para leerlo, compilarlo y ejecutarlo, junto con su informe, la nota, un comentario y
la casilla **Corregido**. Si un archivo cambió mientras cbit estaba cerrado, **Ver los cambios**
muestra las líneas agregadas y quitadas. Una entrega agregada por error se puede **excluir**: queda
tachada, no se cuenta ni se exporta, y sus archivos siguen en el disco. Abrir otro proyecto pide
confirmación, porque implica salir del modo corrección.

Todo se guarda automáticamente en un archivo `.cbitgrade` dentro de esa carpeta. Para continuar otro
día se usa **Preferencias → Exámenes → Seguir corrigiendo…**, o se abre el `.cbitgrade` con Abrir.
La frase no se vuelve a pedir, porque el informe quedó guardado en el archivo. **Exportar a CSV**
genera, junto al `.cbitgrade`, una planilla con la identificación, el nombre, la nota y el
comentario de cada alumno.

Compilar y ejecutar el proyecto de un alumno implica ejecutar su programa en la computadora del
docente. Ante una entrega sospechosa, conviene leer el código antes.

### Exámenes que se defienden en la misma computadora

Si los alumnos entregan por el campus virtual y después defienden el trabajo en la misma
computadora, la frase debe escribirse en esa computadora recién cuando **todos** hayan entregado. La
frase solo sirve para ese examen, y para ese momento el campus ya conserva los archivos entregados.
Si la entrega no es por un campus virtual, conviene corregir en la computadora del docente o anotar
antes el código de entrega.

## Límites conocidos

- El cierre de otros programas solo funciona en Windows. En Linux y macOS el alumno queda limitado
  al proyecto dentro de cbit, pero los demás programas no se cierran.
- Una persona con la clave pública y tiempo suficiente puede fabricar un registro falso completo
  antes de entregar. Borrar o editar líneas del registro, en cambio, queda a la vista.
- Sin permisos de administrador no es posible impedir ni registrar que el programa del alumno lea
  archivos fuera de la carpeta (por ejemplo, con `fopen`). Las copias del código que se guardan en
  cada compilación permanecen en el registro aunque el alumno borre ese código después.

## Preguntas frecuentes

### ¿Hace falta instalar cbit o tener permisos de administrador?

No. La versión portable se ejecuta desde cualquier carpeta, incluida una memoria USB, e incluye el
compilador y el depurador. No requiere permisos de administrador.

### ¿Funciona en Linux y macOS?

El examen funciona, pero el cierre de otros programas solo está disponible en Windows. En Linux y
macOS, cbit limita al alumno al proyecto del examen y registra las compilaciones y los cierres.

### ¿cbit bloquea internet?

No. Con la opción `close`, cbit cierra las ventanas de los navegadores y de los demás programas que
se abran, pero no corta la conexión de la computadora.

### ¿Qué pasa si se corta la luz o se reinicia la computadora?

Al abrir cbit de nuevo, la pantalla de inicio ofrece **Continuar examen** y el trabajo guardado
sigue en el proyecto. El registro anota la interrupción y los archivos que cambiaron mientras cbit
estaba cerrado.

### ¿cbit termina el examen al llegar la hora de fin?

No. El reloj llega a cero, pero el alumno puede seguir trabajando y entregar más tarde. Al corregir
se ve cuántos minutos después de la hora de fin entregó cada alumno, lo que permite otorgar tiempo
extra y saber quién lo usó.

### ¿Qué pasa si se pierde la frase?

Sin la frase no se puede leer el registro de ninguna entrega de ese examen, y no hay forma de
recuperarla. El código de los alumnos sigue disponible dentro de cada `.zip`.

### ¿El alumno puede compilar, ejecutar y depurar?

Sí. Durante el examen, cbit funciona como siempre dentro del proyecto: compila, ejecuta el programa
en la terminal integrada y permite usar el depurador.

### ¿Se pueden cambiar los textos que ve el alumno?

Sí. En el `.cbitexam`, `id_label` define el nombre del campo de identificación (por ejemplo,
"Legajo") y `delivery_note` indica cómo entregar el archivo (por ejemplo, "Sube el archivo .zip al
campus de la materia").

### ¿Cómo llegan las entregas al docente?

cbit deja el `.zip` en el Escritorio del alumno. La forma de entrega la define el docente: un campus
virtual, una memoria USB o una carpeta compartida. Lo recomendable es un medio que registre la hora y
no permita reemplazar el archivo.

### ¿Se puede usar la misma computadora en varios turnos?

Sí. Para cada turno hay que copiar de nuevo la carpeta del examen. Si un alumno abre un examen que ya
se terminó en esa computadora, cbit lo avisa, y el aviso también aparece al corregir.

### ¿Es compatible con los antivirus?

cbit no instala nada, no usa ganchos de teclado ni otras técnicas que los antivirus suelen bloquear,
y nunca cierra las ventanas de los antivirus de la [lista anterior](#otros-programas). En la prueba
hecha en un laboratorio universitario, el antivirus no mostró ningún aviso y cbit cerró los
programas sin problemas. Aun así, se recomienda probarlo con "Solo anotarlos"
en cada laboratorio nuevo.
