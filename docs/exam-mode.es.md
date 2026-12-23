![cbit](images/exam/cbit.svg)

# Modo examen de cbit: guía para docentes

cbit es un entorno para programar en C y C++. Su **modo examen** permite usarlo para tomar exámenes
en una sala de computadoras: mientras dura el examen, el alumno solo puede trabajar en el proyecto
que preparó el docente y, en Windows, cbit cierra los demás programas. Al terminar, el alumno entrega
un archivo `.zip` con su código y con un registro de lo que pasó durante el examen.

cbit no corta la conexión a internet: cierra las ventanas de los navegadores, pero la computadora
sigue conectada. La supervisión en el aula sigue siendo necesaria.

Esta guía explica cómo preparar un examen, cómo se ve desde el lado del alumno y cómo corregir las
entregas. No hace falta conocer cbit de antemano. También está [en inglés](exam-mode.en.md).

> [!IMPORTANT]
> El modo examen es experimental: todavía se está probando en laboratorios. Se recomienda hacer
> una prueba completa en una computadora del laboratorio antes de usarlo en un examen.

## Guía rápida

1. **Descargar.** Bajar cbit de la [página de cbit](https://cbit-ide.vercel.app/#download).
   Para preparar el examen alcanza con cualquier versión: la instalada o la portable.
2. **Preparar.** En cbit, abrir Preferencias (el engranaje, arriba a la derecha), ir a Exámenes y
   presionar Preparar examen. cbit crea el archivo del examen y muestra una frase de cinco
   palabras.
3. **Armar la carpeta y copiarla.** Reunir en una carpeta el proyecto, el archivo del examen y cbit
   portable, y copiarla a cada computadora del laboratorio.
4. **Tomar el examen.** Cada alumno abre cbit, presiona Empezar examen y, al final, Terminar
   examen. Su entrega queda en un `.zip` en el Escritorio.
5. **Corregir.** En Preferencias → Exámenes, presionar Corregir entregas y elegir el archivo del
   examen, los `.zip` de los alumnos y la frase.

> [!IMPORTANT]
> La frase de cinco palabras debe anotarse en un lugar seguro. Sin ella no se pueden leer los
> registros de las entregas, y no hay forma de recuperarla.

## Índice

1. [Cómo funciona](#1-cómo-funciona)
2. [Preparar el examen](#2-preparar-el-examen)
3. [Probar el examen](#3-probar-el-examen)
4. [Copiar el examen a las computadoras](#4-copiar-el-examen-a-las-computadoras)
5. [El día del examen](#5-el-día-del-examen)
6. [Recibir las entregas](#6-recibir-las-entregas)
7. [Corregir las entregas](#7-corregir-las-entregas)
8. [Lista de control](#8-lista-de-control)
9. [Preguntas frecuentes](#9-preguntas-frecuentes)
10. [Anexo técnico](#anexo-técnico)

## 1. Cómo funciona

Antes de los pasos concretos, conviene conocer las piezas que intervienen.

### El archivo del examen

Es un archivo con extensión `.cbitexam` que cbit crea al preparar el examen, por ejemplo
`Primer_parcial_Pilas.cbitexam`. Contiene el título, el horario, el nombre de la carpeta del proyecto y
algunas opciones, como qué hacer con los demás programas. Cuando cbit encuentra este archivo, en lugar de abrirse normalmente muestra la pantalla de
inicio del examen.

El docente debe guardar una copia del archivo del examen. Al corregir, cbit compara el que trae cada
entrega con esa copia para detectar si alguien lo modificó.

### La carpeta del examen

Es lo que se copia a cada computadora. El docente la arma a mano y contiene tres cosas: cbit en su versión portable (que no se
instala), el archivo del examen y el proyecto con el que empiezan los alumnos. El proyecto puede
incluir la consigna y material de consulta en PDF, Markdown o imágenes, que el alumno abre dentro de
cbit.

### La pantalla de inicio

Es lo primero que ve el alumno al abrir cbit. Muestra el título, el horario y lo que va a pasar al
empezar. El botón **Empezar examen** se habilita a la hora de inicio, y el examen comienza recién
cuando el alumno lo presiona. Si en cambio presiona **Salir**, cbit lo anota en el registro.

### El registro

Desde que el alumno empieza hasta que entrega, cbit anota lo que pasa en un archivo llamado
`exam.cbitlog`:

- Cuándo empezó y cuándo terminó.
- Cada compilación, con una copia del código en ese momento.
- Los programas que cerró (o que habría cerrado).
- Cada vez que cbit se cerró y se volvió a abrir, y qué archivos cambiaron mientras estaba cerrado.

Por ejemplo, al corregir, el registro de un alumno puede verse así:

```
19:02  Empezó el examen
19:05  Se cerró Google Chrome
19:31  Compiló con errores        (Ver el código)
19:34  Compiló sin errores        (Ver el código)
20:10  cbit se volvió a abrir y el examen continuó
20:10  Archivos cambiados mientras cbit estaba cerrado: pila.c
20:52  Entrega de Pérez, Juan (40123456), código N2JB-9ERB-02AB
```

En este caso, el docente puede ver qué tenía el código a las 19:31 y a las 19:34, y qué cambió en
`pila.c` entre que cbit se cerró y las 20:10.

Cada línea del registro se guarda **cifrada**: el alumno no puede leerla ni modificarla sin que se
note. Solo puede leerla quien tenga la frase del examen.

### La frase

Al preparar el examen, cbit genera una frase de cinco palabras al azar, por ejemplo
`cobre lápiz ruina trucha vapor`. Funciona como la llave que abre los registros. cbit no la guarda en
ningún lugar: si se pierde, los registros de ese examen quedan ilegibles. El docente la escribe solo
al corregir.

Por ejemplo, el docente prepara el examen el lunes y anota la frase en su cuaderno. El examen es el
jueves. El viernes, en su casa, abre las entregas en cbit y escribe la frase. Los alumnos nunca la
vieron, así que ninguno pudo leer ni editar su registro.

### La entrega

Al presionar **Terminar examen**, el alumno escribe su identificación, apellido y nombre, y cbit
crea un archivo `.zip` en el Escritorio con el nombre `DNI_Apellido_Nombre.zip`. Contiene el
proyecto, el archivo del examen y el registro. Por ejemplo:

```
40123456_Perez_Juan.zip
├── pila/                           ← el proyecto, como quedó al terminar
│   ├── pila.cbit
│   ├── main.c
│   └── …
├── Primer_parcial_Pilas.cbitexam   ← el archivo del examen
└── exam.cbitlog                    ← el registro cifrado
```
 Cómo llega ese archivo al docente (campus virtual,
memoria USB u otro medio) lo decide el docente.

### El código de entrega

Al terminar, cbit también muestra un código corto como `N2JB-9ERB-02AB`, que resume todo lo
entregado. Si el archivo cambia aunque sea en un carácter, el código cambia. Sirve cuando el alumno
se lleva el archivo y lo entrega más tarde: el docente anota el código al final del examen y, al
corregir, comprueba que coincida. Si las entregas se suben a un campus virtual que registra la hora
y no permite reemplazar archivos, el código no es necesario y se puede ocultar.

Por ejemplo, el campus de la materia está caído y los alumnos no pueden subir el `.zip`. Cada alumno
le muestra al docente el código de su pantalla antes de irse, y el docente lo anota junto a su
nombre: Juan Pérez, `N2JB-9ERB-02AB`. A la noche, Juan sube el archivo desde su casa. Al corregir,
cbit calcula el código de ese archivo:

- Si es `N2JB-9ERB-02AB`, el archivo es exactamente el que entregó en el aula.
- Si es distinto, el archivo cambió después del examen, aunque sea en una sola letra.

## 2. Preparar el examen

### Paso 1. Armar el proyecto

Conviene empezar por una carpeta vacía para el examen, por ejemplo `Examen/`. El proyecto va dentro
de ella, y ahí mismo cbit va a crear el archivo del examen en el paso 4.

El examen parte de un proyecto común de cbit: una carpeta con los archivos de código y un archivo
`.cbit` con su configuración. Para crear uno, en cbit se usa el botón **Nuevo** (el primero de la
barra de herramientas) y se elige **Proyecto**.

Dentro de la carpeta del proyecto se pueden agregar la consigna y el material de consulta, por
ejemplo en una subcarpeta `material/`. Durante el examen, el alumno los abre en una pestaña de cbit,
sin salir del examen. Al terminar este paso, la carpeta queda así:

```
Examen/
└── pila/                     ← el proyecto
    ├── pila.cbit             ← la configuración del proyecto
    ├── main.c
    ├── pila.c
    ├── pila.h
    └── material/
        └── consigna.pdf      ← la consigna y el material de consulta
```

La consigna y el código se pueden seguir cambiando después de crear el examen, hasta una hora antes
del inicio. Desde ese momento, el proyecto solo se abre como examen.

### Paso 2. Abrir Preparar examen

Las herramientas para docentes están en **Preferencias**, que se abre con el ícono de engranaje
arriba a la derecha (o con Ctrl+,). En la sección **Exámenes** se presiona **Preparar examen…**

![La ventana Preparar examen, con todos los campos completos](images/exam/1-preparar.png)

### Paso 3. Completar los datos

| Campo | Para qué sirve |
|---|---|
| Carpeta del proyecto | La carpeta del paso 1. Si hay un proyecto abierto, aparece elegida. |
| Título | El nombre que ve el alumno, por ejemplo "Primer parcial: Pilas". |
| Día, Empieza, Termina | El horario del examen, en la hora de las computadoras del laboratorio. |
| Campo de identificación | Qué dato identifica al alumno, por ejemplo "DNI" o "Legajo". |
| Cómo entregar | La indicación que ve el alumno al terminar, por ejemplo "Sube el archivo .zip al campus de la materia". |
| Mostrar el código de entrega al terminar | Si el alumno ve el código de entrega. Ver [El código de entrega](#el-código-de-entrega). |
| Otros programas | "Cerrarlos" para el examen real. "Solo anotarlos (para probar)" no cierra nada y solo anota lo que habría cerrado. Ver el [Anexo A](#anexo-a-otros-programas). |

### Paso 4. Crear el examen y anotar la frase

Al presionar **Crear examen**, cbit guarda el archivo del examen en la carpeta que contiene al
proyecto y muestra la frase. El nombre del archivo sale del título del examen:

```
Examen/
├── Primer_parcial_Pilas.cbitexam   ← nuevo: el archivo del examen
└── pila/
    └── …
```

![La ventana Examen listo, con la ubicación del archivo y la frase](images/exam/2-frase.png)

> [!IMPORTANT]
> La frase debe anotarse antes de cerrar esta ventana. El botón **Copiar** la copia al
> portapapeles. Al escribirla después, las mayúsculas y los acentos no importan.

### Paso 5. Guardar una copia del archivo del examen

**Mostrar en la carpeta** abre la carpeta donde quedó el archivo `.cbitexam`. Conviene guardar una
copia en un lugar al que los alumnos no tengan acceso, por ejemplo en la computadora del docente.

## 3. Probar el examen

Antes del día del examen, conviene probarlo en una computadora del laboratorio, tal como lo haría un
alumno. El examen real no sirve para eso: su botón **Empezar examen** recién se habilita a la hora de
inicio. Por eso se prepara un **examen de prueba** aparte, con el horario del momento de la prueba:

1. Crear una carpeta `Prueba/`, separada de `Examen/`, y copiar adentro la carpeta del proyecto.
   Tiene que estar separada porque cbit no abre una carpeta que tenga dos archivos de examen.
2. Con **Preparar examen**, crear un examen sobre esa copia, con el título "Prueba", el horario de
   ahora y "Solo anotarlos" en Otros programas. Tiene su propia frase, distinta de la del examen
   real.
3. Agregar cbit portable a `Prueba/` (ver la [sección 4](#4-copiar-el-examen-a-las-computadoras)) y
   copiar `Prueba/` a una computadora del laboratorio.
   En la computadora del docente quedan las dos carpetas, una al lado de la otra:

   ```
   Documentos/
   ├── Examen/                       ← el examen real
   │   ├── Primer_parcial_Pilas.cbitexam
   │   └── pila/
   └── Prueba/                       ← el examen de prueba
       ├── cbit/
       ├── Prueba.cbitexam
       └── pila/                     ← copia del proyecto
   ```

4. En esa computadora, abrir cbit, presionar **Empezar examen**, abrir algún programa, compilar y
   presionar **Terminar examen**.
5. Corregir esa entrega (ver [Corregir las entregas](#7-corregir-las-entregas)) con la frase de la
   prueba, para ver cómo funciona y qué programas se habrían cerrado.

Con "Solo anotarlos" no se cierra nada, y la corrección muestra qué programas se habrían cerrado. Si
aparece uno que el laboratorio necesita, conviene saberlo antes del examen.

> [!IMPORTANT]
> "Solo anotarlos" es para la prueba. El examen real tiene que tener "Cerrarlos" en Otros programas.

## 4. Copiar el examen a las computadoras

La carpeta del examen se arma a mano. Después del paso 4 de la preparación ya contiene el proyecto
y el archivo del examen. Falta agregarle cbit portable, para que quede así:

```
Examen/
├── cbit/                           ← nuevo: cbit portable
│   ├── cbit.exe
│   └── toolchain/                  ← el compilador y el depurador
├── Primer_parcial_Pilas.cbitexam   ← el archivo del examen
└── pila/                           ← el proyecto
    ├── pila.cbit
    ├── main.c
    ├── pila.c
    ├── pila.h
    └── material/
        └── consigna.pdf
```

Para la carpeta `cbit/`, en la sección de descargas de la
[página de cbit](https://cbit-ide.vercel.app/#download) se elige el **.zip portable** de Windows de
64 bits (el de 32 bits, solo para computadoras de 32 bits). Se descomprime dentro de `Examen/` y a la
carpeta resultante se le pone el nombre `cbit`. La versión portable incluye el
compilador y no requiere instalación ni permisos de administrador.

Esa carpeta se copia completa a cada computadora, por ejemplo al Escritorio o a una carpeta de
documentos. Para abrir el examen, el alumno abre `cbit\cbit.exe`: cbit encuentra el archivo del
examen en la carpeta de arriba.

### Varios turnos

Cada archivo de examen tiene un solo horario. Si el mismo examen se toma en dos turnos, cada turno
necesita su propio examen: se prepara uno por turno, cada uno con su carpeta, su horario y su frase.
Por ejemplo, para un turno mañana y uno tarde, con los títulos "Pilas mañana" y "Pilas tarde":

```
Documentos/
├── Examen mañana/
│   ├── cbit/
│   ├── Pilas_manana.cbitexam   ← 9:00 a 11:00, con su frase
│   └── pila/
└── Examen tarde/
    ├── cbit/
    ├── Pilas_tarde.cbitexam    ← 19:00 a 21:00, con otra frase
    └── pila/
```

Al corregir, las entregas de cada turno se abren con el archivo del examen de ese turno.

Si la misma computadora se usa en varios turnos, hay que copiar la carpeta de cada turno antes de
que empiece, en lugar de reutilizar la del turno anterior. Si un alumno abre un examen que ya se
terminó en esa computadora, cbit lo avisa, pero no lo impide.

> [!NOTE]
> El archivo del examen también puede ir dentro de la carpeta del proyecto. Si cbit está instalado
> en la computadora, el examen también se abre con doble clic sobre el archivo `.cbitexam`.

## 5. El día del examen

### La pantalla de inicio

El alumno abre cbit y ve la pantalla de inicio. Antes del horario de inicio, el botón **Empezar
examen** está en espera.

> [!WARNING]
> Al empezar, cbit también cierra los programas que **ya estaban abiertos**. Si uno no se cierra en
> 5 segundos, por ejemplo porque pregunta si guardar los cambios, cbit lo cierra a la fuerza y se
> pierde lo que no estaba guardado. Antes de empezar, conviene pedir a los alumnos que guarden y
> cierren todo.

![La pantalla de inicio del examen, con el horario y lo que pasa al empezar](images/exam/3-inicio.png)

### Durante el examen

Al empezar, cbit vacía el portapapeles y abre el proyecto. El alumno trabaja como en cualquier
proyecto de cbit: edita, compila, ejecuta su programa en la parte inferior de la ventana y puede usar
el depurador. Arriba a la derecha aparecen el tiempo restante y el botón **Terminar examen**.

cbit no guarda solo mientras el alumno escribe, pero guarda todos los archivos cada vez que compila y
al terminar el examen. Si se corta la luz, se pierde lo escrito desde la última vez que guardó o
compiló.

![cbit durante el examen, con el reloj y el botón Terminar examen arriba a la derecha](images/exam/4-examen.png)

| Si el alumno… | cbit… |
|---|---|
| abre otro programa | en Windows, lo cierra, emite un sonido y lo anota en el registro. |
| intenta abrir un archivo fuera del proyecto | no lo permite: durante el examen faltan Abrir, los proyectos recientes y los enlaces. |
| cierra cbit o se reinicia la computadora | al volver a abrirlo ofrece **Continuar examen**, y anota qué archivos cambiaron mientras estaba cerrado. |
| sigue trabajando después de la hora de fin | lo deja seguir. Al corregir se ve cuántos minutos después entregó. |

El reloj se pone amarillo cuando quedan 15 minutos y rojo cuando quedan 5. El alumno puede ocultarlo
con el ícono del ojo.

### Alumnos que llegan tarde

Un alumno que llega tarde, pero antes de la hora de fin, empieza normalmente. El reloj cuenta hasta la
misma hora de fin que el resto, así que pierde el tiempo de la demora. Si el docente quiere
compensarlo, puede dejarlo seguir después de la hora de fin: cbit no lo impide, y al corregir se ve
cuántos minutos después entregó.

Si llega después de la hora de fin, por ejemplo para rendir en otro horario con autorización, la
pantalla de inicio ofrece **Empezar fuera de horario**. Tiene la misma duración que el resto, contada
desde que empieza, y al corregir figura como "Empezó fuera de horario".

### Terminar el examen

Al presionar **Terminar examen**, el alumno completa su identificación, apellido y nombre. Puede
dejar una nota para el docente, por ejemplo "empecé tarde, con autorización", que se ve al corregir.
La ventana muestra qué archivos se van a entregar y el resultado de la última compilación.

![La ventana Terminar examen, con los datos del alumno](images/exam/5-terminar.png)

Para evitar entregas por error, el botón **Terminar y entregar** debe mantenerse presionado. Después
de entregar ya no se puede editar el proyecto. cbit muestra dónde quedó el `.zip`, la indicación de
"Cómo entregar" y, si se eligió mostrarlo, el código de entrega.

## 6. Recibir las entregas

Cada alumno termina con un archivo `DNI_Apellido_Nombre.zip` en el Escritorio de su computadora. La
forma de recibirlos la elige el docente, y el texto de "Cómo entregar" se la recuerda al alumno.

> [!TIP]
> Lo más seguro es un medio que registre la hora y no permita reemplazar el archivo, como la tarea
> de un campus virtual. Si el alumno se lleva el archivo para entregarlo más tarde, conviene anotar
> su código de entrega antes de que se retire.

> [!IMPORTANT]
> Si los alumnos defienden el examen en la misma computadora después de entregar, la frase debe
> escribirse en esa computadora recién cuando **todos** hayan entregado. Con la frase, un alumno que
> todavía no entregó podría editar su registro sin que se note. Hasta ese momento, conviene corregir
> en la computadora del docente.

## 7. Corregir las entregas

### Abrir las entregas

1. En **Preferencias → Exámenes**, presionar **Corregir entregas…**
2. En "Archivo original del examen", elegir la copia del `.cbitexam` que guardó el docente.
3. En "Entregas", elegir los archivos `.zip` de los alumnos, o la carpeta donde están todos.
4. Escribir la frase del examen.
5. Elegir una carpeta vacía donde cbit va a descomprimir las entregas.

cbit descomprime cada entrega en su propia subcarpeta y pasa al **modo corrección**. Por ejemplo, si
se eligió la carpeta `Correcciones/`:

```
Correcciones/
├── Primer_parcial_Pilas.cbitgrade   ← notas, comentarios e informes
├── 38987654_Gomez_Ana/              ← la entrega de Ana Gómez
│   ├── pila/
│   ├── Primer_parcial_Pilas.cbitexam
│   └── exam.cbitlog
└── 40123456_Perez_Juan/
    └── …
```

Los `.zip` originales no se modifican.

### El panel de corrección

A la derecha aparece la lista de alumnos. Al elegir uno, su proyecto se abre en cbit: se puede leer,
compilar y ejecutar como cualquier otro.

![El modo corrección, con el proyecto del alumno a la izquierda y su informe a la derecha](images/exam/6-correccion.png)

La captura corresponde a un examen de prueba con "Solo anotarlos", por eso dice que 4 programas "se
habrían cerrado (simulación)". En un examen real dice cuántos se cerraron.

Para cada alumno, el panel muestra:

- Tres comprobaciones con ✓ o ✘: **Archivo del examen** (es igual a la copia del docente),
  **Registro** (no falta ni se modificó ninguna línea) y **Archivos** (el código es el mismo que
  tenía al terminar).
- El código de entrega, a qué hora empezó y terminó, cuántos programas se cerraron y cuántas veces
  compiló.
- En rojo, los avisos que conviene mirar, por ejemplo archivos modificados mientras cbit estaba
  cerrado o una entrega muy posterior a la hora de fin (la lista completa está en el
  [Anexo C](#anexo-c-qué-se-revisa-al-corregir)).
- **Ver el registro**, que despliega todo lo anotado durante el examen, con el código de cada
  compilación.
- Los campos **Nota** y **Comentario** y la casilla **Corregido**, para el docente.

Los alumnos con algo para revisar aparecen marcados con ✘ en la lista.

### Qué hacer ante un ✘ o un aviso

Un ✘ o un aviso no prueba por sí solo que hubo trampa. Algunos tienen explicaciones comunes:

| Aviso | Posible explicación sin trampa | Qué revisar |
|---|---|---|
| ✘ en Archivo del examen | Se eligió el archivo de otro examen o de otro turno al corregir. | Que la copia elegida sea la de ese examen y ese turno. |
| ✘ en Registro | Rara vez tiene una explicación inocente. | **Ver el registro**: qué líneas faltan o se alteraron. |
| ✘ en Archivos | Rara vez tiene una explicación inocente: el código cambió después de terminar. | Volver a descargar la entrega del campus. Si se anotó el código de entrega, compararlo. |
| Archivos modificados mientras cbit estaba cerrado | Un programa de sincronización, como OneDrive, tocó los archivos. | **Ver los cambios**: si se agregó código, quién lo escribió. |
| Examen ya terminado en esa computadora | Un turno anterior usó la misma carpeta sin volver a copiarla. | Las líneas atenuadas del registro son de ese alumno anterior. |
| Inicio fuera de horario | Una llegada tarde autorizada. | La nota que dejó el alumno al terminar. |
| Minutos después de la hora de fin | Tiempo extra dado en el aula. | Si se lo dio el docente. |
| `.zip` descomprimido y vuelto a armar | El alumno lo abrió para revisarlo y lo volvió a comprimir. | Que Archivos tenga ✓. |
| El nombre del archivo no coincide con los datos | El campus virtual le agregó un prefijo al descargarlo, o el alumno corrigió una errata en el nombre. | Los datos que escribió el alumno al terminar. |
| Más de un cbit usado | Se abrió una vez el cbit instalado en lugar del portable. | Las ubicaciones de cbit en el registro. |

### Guardar y continuar otro día

Todo lo que se escribe en el panel se guarda solo, en un archivo `.cbitgrade` dentro de la carpeta
elegida. Para continuar otro día: **Preferencias → Exámenes → Seguir corrigiendo…**, sin volver a
escribir la frase. **Exportar a CSV** genera una planilla con la identificación, el nombre, la nota
y el comentario de cada alumno, que se puede abrir con cualquier programa de hojas de cálculo.

> [!TIP]
> Compilar y ejecutar el proyecto de un alumno implica ejecutar su programa en la computadora del
> docente. Ante una entrega sospechosa, conviene leer el código antes de ejecutarlo.

## 8. Lista de control

Antes del día del examen, conviene comprobar cada punto:

- [ ] El proyecto está armado, con la consigna y el material dentro de su carpeta.
- [ ] El examen está creado y la frase está anotada en un lugar seguro.
- [ ] Hay una copia del archivo `.cbitexam` fuera de las computadoras del laboratorio.
- [ ] Se hizo una prueba completa en una computadora del laboratorio y se corrigió esa entrega.
- [ ] El examen real tiene "Cerrarlos" en Otros programas.
- [ ] La fecha y la hora de las computadoras del laboratorio son correctas.
- [ ] La carpeta del examen está copiada en cada computadora.
- [ ] Los alumnos saben cómo entregar el `.zip`.
- [ ] Al empezar, los alumnos guardan y cierran los programas que tengan abiertos.

## 9. Preguntas frecuentes

### ¿Hace falta instalar cbit o tener permisos de administrador?

No. La versión portable funciona desde cualquier carpeta, incluida una memoria USB, e incluye el
compilador y el depurador.

### ¿Funciona en Linux y macOS?

Sí, pero el cierre de otros programas solo está disponible en Windows. En Linux y macOS, cbit limita
al alumno al proyecto del examen y lleva el registro igual.

### ¿cbit bloquea internet?

No. Cierra las ventanas de los navegadores y de los demás programas que se abran, pero no corta la
conexión de la computadora.

### ¿Qué pasa si se corta la luz o se reinicia la computadora?

Al abrir cbit de nuevo, la pantalla de inicio ofrece **Continuar examen** y lo guardado sigue en el
proyecto. El registro anota la interrupción y los archivos que cambiaron mientras cbit estaba
cerrado.

### ¿cbit termina el examen al llegar la hora de fin?

No. El reloj llega a cero, pero el alumno puede seguir trabajando. Al corregir se ve cuántos minutos
después de la hora de fin entregó cada uno, lo que permite dar tiempo extra y saber quién lo usó.

### ¿Qué pasa si se pierde la frase?

No se pueden leer los registros de ese examen, y no hay forma de recuperarla. El código de los
alumnos sigue disponible dentro de cada `.zip`.

### ¿Se pueden cambiar los textos que ve el alumno?

Sí. El campo de identificación y la indicación de cómo entregar se eligen al preparar el examen. El
título también.

### ¿Es compatible con los antivirus?

cbit no instala nada ni usa técnicas que los antivirus suelen bloquear, y nunca cierra las ventanas
de los antivirus más comunes (la lista está en el [Anexo A](#anexo-a-otros-programas)). En la prueba
hecha en un laboratorio universitario, el antivirus no mostró ningún aviso.

### ¿El alumno puede hacer trampa igual?

El modo examen dificulta las trampas y deja constancia de muchas, pero no las impide todas. Por
ejemplo, no impide que el programa del alumno lea archivos de otras carpetas de la computadora. La
supervisión en el aula sigue siendo necesaria. El [Anexo D](#anexo-d-alcance-y-límites) detalla qué
protege y qué no.

## Anexo técnico

Esta parte es para quienes quieran conocer el detalle de cada opción y cómo funciona cbit por dentro.
No es necesaria para tomar un examen.

### Anexo A. Otros programas

La opción "Otros programas" solo tiene efecto en Windows.

| Valor | Comportamiento |
|---|---|
| Cerrarlos (`close`) | Cierra las ventanas de los demás programas como si el alumno presionara la ✕. Si después de 5 segundos el programa sigue con ventanas abiertas, lo cierra a la fuerza. Emite un sonido y lo anota en el registro. |
| Solo anotarlos (`simulate`) | No cierra nada y anota lo que habría cerrado. |
| No hacer nada (`off`) | No cierra ni anota. Solo se puede elegir editando el archivo del examen. |

cbit cierra **ventanas**. Los programas sin ventana, como los servicios o el motor del antivirus, no
se modifican. Nunca se cierran:

- Los componentes de Windows: el escritorio, la barra de tareas, el menú Inicio, la búsqueda y los
  avisos del sistema.
- Las herramientas de accesibilidad: Narrador, Lupa y teclado en pantalla.
- Los avisos y paneles de los antivirus instalados en Archivos de programa: Windows Defender,
  HP Wolf Security (Sure Click), Avast, AVG, Bitdefender, ESET, Kaspersky, Malwarebytes, McAfee,
  Norton, Symantec, Sophos, Trend Micro, Panda, CrowdStrike y SentinelOne.
- Los programas que inicia cbit: el compilador, el depurador y el programa del alumno.

Un programa abierto como administrador no se puede cerrar desde cbit. En ese caso queda anotado como
"No se pudo cerrar" y se ve al corregir.

### Anexo B. El archivo .cbitexam

Es un archivo de texto en formato TOML. Se puede abrir con cualquier editor de texto y también
escribir a mano a partir de la plantilla [`exam-template.cbitexam`](exam-template.cbitexam).

| Campo | Contenido |
|---|---|
| `title` | Título del examen. |
| `subtitle` | Texto opcional debajo del título, por ejemplo el nombre de la materia. |
| `start`, `end` | Inicio y fin, en hora local: `"2027-04-20 19:00"`. |
| `project` | Nombre de la carpeta del proyecto, junto al archivo. |
| `id_label` | Nombre del campo de identificación. Vacío usa el texto por defecto. |
| `delivery_note` | Indicación para entregar. |
| `show_code` | `true` o `false`: si se muestra el código de entrega. |
| `watchdog` | `"close"`, `"simulate"` u `"off"` ([Anexo A](#anexo-a-otros-programas)). |
| `public_key` | Clave pública con la que se cifra el registro. |

La clave pública siempre la genera cbit a partir de la frase, así que no se puede elegir una frase
propia. cbit busca el archivo del examen en su propia carpeta, en la carpeta superior y en las
subcarpetas de esta, y debe encontrar uno solo. También se le puede pasar la ruta como argumento:
`cbit.exe "Primer_parcial_Pilas.cbitexam"`.

Desde una hora antes del inicio hasta el final, y mientras haya un examen empezado y no entregado,
el proyecto solo se abre como examen, con cualquier cbit, incluso uno instalado. El registro anota
qué cbit se usó (versión y ubicación). Días antes, el docente puede abrir el proyecto normalmente
para prepararlo.

El registro se guarda en la carpeta oculta `.cbit-exam`, dentro del proyecto. El estado del examen
(empezado, terminado) se guarda en la carpeta de datos de cbit del usuario, con una copia en
`.cbit-exam`.

### Anexo C. Qué se revisa al corregir

Además de las tres comprobaciones, el informe puede mostrar estos avisos:

- Archivos modificados mientras cbit estaba cerrado. **Ver los cambios** muestra las líneas
  agregadas y quitadas.
- Un inicio fuera de horario.
- Un examen que ya se había terminado en esa computadora: el alumno empezó de nuevo y volvió a
  entregar.
- Los minutos transcurridos después de la hora de fin.
- Un `.zip` que se descomprimió y se volvió a armar.
- Un nombre de archivo que no coincide con los datos escritos al terminar.
- Más de un cbit usado en el mismo examen.

Las líneas de un alumno anterior en la misma computadora aparecen atenuadas. Una entrega agregada
por error se puede **excluir**: queda tachada, no se cuenta ni se exporta, y sus archivos siguen en
el disco.

### Anexo D. Alcance y límites

cbit se ejecuta en la computadora del alumno y su código es abierto, por lo que nada de lo que
guarda en esa computadora puede considerarse secreto. Con esa limitación, el modo examen permite:

- Mantener al alumno dentro del proyecto y cerrar los programas que abra.
- Dejar constancia de lo que pasó durante el examen.
- Comprobar que la entrega no se modificó **después** de terminar el examen.

Por sí solo no prueba que nada se haya modificado **durante** el examen. Las referencias que no se
pueden falsificar están fuera de la computadora del alumno: la copia del archivo del examen que
guarda el docente, el horario, la hora en que la entrega llegó al campus virtual y la supervisión en
el aula.

Límites conocidos:

- El cierre de otros programas solo funciona en Windows.
- Una persona con conocimientos de programación, la clave pública y tiempo suficiente puede fabricar
  un registro falso completo antes de entregar. Borrar o editar líneas sueltas, en cambio, queda a la
  vista.
- Sin permisos de administrador no es posible impedir ni registrar que el programa del alumno lea
  archivos fuera de la carpeta (por ejemplo, con `fopen`). Las copias del código que se guardan en
  cada compilación permanecen en el registro aunque el alumno borre ese código después.

### Anexo E. Cómo se protege el registro

- **La frase y las claves.** La frase se elige al azar de una lista de 2048 palabras (las listas
  BIP-39, en el idioma de la interfaz). Con Argon2id se obtiene de ella un par de claves X25519. Solo
  la clave pública va en el archivo del examen. La privada no se guarda: se vuelve a calcular a
  partir de la frase al corregir.
- **Las líneas del registro.** Cada línea se cifra como una "caja sellada" (`crypto_box`) para la
  clave pública, con una clave descartable por línea. Ni el propio cbit del alumno puede leer lo que
  ya escribió.
- **La cadena.** Cada línea incluye la huella (SHA-256) de la anterior, así que quitar, cambiar o
  reordenar una línea rompe la cadena y se ve al corregir.
- **El código de entrega.** Son 60 bits de la huella SHA-256 de todo lo entregado, escritos en 12
  caracteres.
