# Modo examen de cbit: guía para docentes

El modo examen permite tomar un examen de programación en C o C++ con cbit. Durante el examen, el
alumno solo puede trabajar en el proyecto que preparó el docente y, en Windows, cbit cierra los
demás programas que se abran. Al terminar, cbit genera un archivo `.zip` con el código del alumno y
un registro cifrado de lo ocurrido.

> [!IMPORTANT]
> El modo examen es experimental: todavía se está probando en laboratorios. Se recomienda hacer
> una prueba completa en una computadora del laboratorio antes de usarlo en un examen.

## Guía rápida

1. **Preparar.** En cbit, Preferencias → Exámenes → Preparar examen. Se elige el proyecto y el
   horario, y cbit crea un archivo `.cbitexam` y una frase de cinco palabras.
2. **Copiar.** La carpeta del examen, con cbit portable, se copia a cada computadora.
3. **Tomar el examen.** El alumno abre cbit, presiona Empezar examen y, al final, Terminar examen.
   Su entrega queda en un `.zip` en el Escritorio.
4. **Corregir.** En cbit, Preferencias → Exámenes → Corregir entregas, con el `.cbitexam` original,
   los `.zip` y la frase.

> [!IMPORTANT]
> La frase de cinco palabras debe anotarse. Sin ella no se pueden leer los registros de las
> entregas, y no hay forma de recuperarla.

> [!TIP]
> Antes del examen conviene hacer una prueba en una computadora del laboratorio con la opción
> "Solo anotarlos", que no cierra ningún programa.

## Índice

1. [Antes del examen](#antes-del-examen)
2. [Preparar el examen](#preparar-el-examen)
3. [Copiar el examen a las computadoras](#copiar-el-examen-a-las-computadoras)
4. [Durante el examen](#durante-el-examen)
5. [Corregir las entregas](#corregir-las-entregas)
6. [Preguntas frecuentes](#preguntas-frecuentes)
7. [Anexo A. Otros programas](#anexo-a-otros-programas)
8. [Anexo B. El archivo .cbitexam](#anexo-b-el-archivo-cbitexam)
9. [Anexo C. Qué se revisa al corregir](#anexo-c-qué-se-revisa-al-corregir)
10. [Anexo D. Alcance y límites](#anexo-d-alcance-y-límites)

## Antes del examen

- [ ] El proyecto está armado, con la consigna y el material dentro de su carpeta.
- [ ] El examen está creado y la frase está anotada en un lugar seguro.
- [ ] Hay una copia del `.cbitexam` guardada fuera de las computadoras del laboratorio.
- [ ] Se hizo una prueba completa en una computadora del laboratorio.
- [ ] La fecha y la hora de las computadoras del laboratorio son correctas.
- [ ] La carpeta del examen está copiada en cada computadora.
- [ ] Los alumnos saben cómo entregar el `.zip` (campus virtual, memoria USB u otro medio).

## Preparar el examen

1. Armar el proyecto con el que comienzan los alumnos. Es un proyecto común de cbit, con su archivo
   `.cbit`. La consigna y el material de consulta pueden ir dentro del proyecto, por ejemplo en una
   carpeta `material/`: cbit abre los PDF, los archivos Markdown (`.md`) y las imágenes en una
   pestaña.
2. En cbit, abrir **Preferencias → Exámenes → Preparar examen…**
3. Elegir la carpeta del proyecto y completar el título, el día y el horario, el nombre del campo de
   identificación (por ejemplo "DNI" o "Legajo"), las indicaciones para entregar y si se muestra el
   código de entrega.
4. Presionar **Crear examen**. cbit guarda el archivo `<título>.cbitexam` junto a la carpeta del
   proyecto y muestra la frase, por ejemplo `cobre lápiz ruina trucha vapor`.
5. Guardar una copia del `.cbitexam`. Al corregir, cada entrega se compara con esa copia.

> [!IMPORTANT]
> cbit no guarda la frase en ningún lugar. Las mayúsculas y los acentos no importan al escribirla.

> [!TIP]
> Para probar el examen, se puede abrir el `.cbitexam` con **Abrir** sobre una **copia** de la
> carpeta. La prueba deja un registro dentro del proyecto, en la carpeta oculta `.cbit-exam`. En la
> pantalla de inicio, **Salir** vuelve a cbit sin anotar nada.

La opción "Otros programas" define qué hace cbit, en Windows, con los demás programas que se abran.
Se explica en el [Anexo A](#anexo-a-otros-programas).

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

La carpeta `cbit/` sale del archivo `cbit_<versión>_x64-portable.zip` de la
[página de descargas](https://github.com/alexxe1/cbit/releases/latest) (`x86` para computadoras de
32 bits). Se descomprime y se le cambia el nombre a la carpeta. La versión portable incluye su
propio compilador, así que no hace falta instalar nada en las computadoras del laboratorio.

> [!IMPORTANT]
> Si la misma computadora se usa en varios turnos, hay que copiar la carpeta de nuevo para cada
> turno. cbit avisa si el examen ya se terminó en esa computadora, pero no lo bloquea.

> [!NOTE]
> El `.cbitexam` también puede ir dentro de la carpeta del proyecto. cbit lo busca en su propia
> carpeta, en la carpeta superior y en las subcarpetas de esta, y debe encontrar uno solo. Con cbit
> instalado, el examen también se abre con doble clic sobre el `.cbitexam`, o pasando su ruta como
> argumento: `cbit.exe "Primer parcial.cbitexam"`.

Desde una hora antes del inicio hasta el final, y mientras haya un examen empezado y no entregado,
el proyecto solo se abre como examen, con cualquier cbit. Unos días antes, el docente puede abrir el
proyecto con normalidad para prepararlo.

## Durante el examen

| El alumno | cbit |
|---|---|
| Abre cbit antes del horario | Muestra la pantalla de inicio, con el botón en espera. |
| Presiona **Empezar examen** | Vacía el portapapeles y abre el proyecto. Quita Abrir, los proyectos recientes, los enlaces y las actualizaciones. |
| Trabaja en el proyecto | Compila, ejecuta en la terminal integrada y depura como siempre. Guarda una copia del código en cada compilación. |
| Abre otro programa | En Windows, lo cierra, emite un sonido y lo anota. |
| Cierra cbit o reinicia la computadora | Al volver a abrirlo, ofrece **Continuar examen** y anota qué archivos cambiaron mientras estaba cerrado. |
| Presiona **Terminar examen** | Pide la identificación, el apellido, el nombre y una nota opcional para el docente, y crea `DNI_Apellido_Nombre.zip` en el Escritorio. |

Un reloj en la parte superior muestra el tiempo restante. Se pone amarillo cuando quedan 15 minutos y
rojo cuando quedan 5. Al llegar a cero el examen no se cierra: el alumno puede seguir y, al corregir,
se ve cuántos minutos después de la hora de fin entregó.

> [!TIP]
> Para un alumno que llegó tarde con autorización, después de la hora de fin aparece **Empezar
> fuera de horario**. Ese alumno tiene la misma duración que el resto, contada desde que empieza, y
> al corregir figura como "Empezó fuera de horario".

> [!NOTE]
> Para evitar entregas accidentales, el botón de entrega debe mantenerse presionado. El `.zip`
> contiene el proyecto, el `.cbitexam` y el registro `exam.cbitlog`. Si no hay Escritorio, queda en
> la carpeta del examen.

### El código de entrega

Al terminar aparece un código como `N2JB-9ERB-02AB`, que resume todo lo entregado. Sirve cuando el
alumno se lleva el archivo y lo entrega más tarde: el docente anota el código al finalizar el examen
y, al corregir, comprueba si el archivo cambió. Si la entrega se sube a un campus virtual que
registra la hora y no permite reemplazar archivos, el código no es necesario y se puede ocultar con
`show_code = false`.

## Corregir las entregas

1. En cbit, abrir **Preferencias → Exámenes → Corregir entregas…**
2. Elegir el `.cbitexam` original. No hace falta tener la carpeta del proyecto al lado.
3. Elegir los archivos `.zip` de las entregas, o la carpeta que los contiene.
4. Escribir la frase.
5. Elegir una carpeta donde descomprimir las entregas.

cbit pasa al modo corrección. A la derecha aparece la lista de alumnos, con ✘ en los que conviene
revisar. Al elegir uno, su proyecto se abre en cbit para leerlo, compilarlo y ejecutarlo, junto con
su informe, la nota, un comentario y la casilla **Corregido**. Lo que muestra el informe se detalla
en el [Anexo C](#anexo-c-qué-se-revisa-al-corregir).

Todo se guarda automáticamente en un archivo `.cbitgrade` dentro de esa carpeta. Para continuar otro
día, se usa **Preferencias → Exámenes → Seguir corrigiendo…** o se abre el `.cbitgrade` con Abrir, y
la frase no se vuelve a pedir. **Exportar a CSV** genera una planilla con la identificación, el
nombre, la nota y el comentario de cada alumno.

> [!IMPORTANT]
> Si los alumnos entregan por el campus virtual y después defienden el trabajo en la misma
> computadora, la frase debe escribirse en esa computadora recién cuando **todos** hayan
> entregado. Si la entrega no es por un campus virtual, conviene corregir en la computadora del
> docente o anotar antes el código de entrega.

> [!TIP]
> Compilar y ejecutar el proyecto de un alumno implica ejecutar su programa en la computadora del
> docente. Ante una entrega sospechosa, conviene leer el código antes.

## Preguntas frecuentes

### ¿Hace falta instalar cbit o tener permisos de administrador?

No. La versión portable se ejecuta desde cualquier carpeta, incluida una memoria USB, e incluye el
compilador y el depurador. No requiere permisos de administrador.

### ¿Funciona en Linux y macOS?

El examen funciona, pero el cierre de otros programas solo está disponible en Windows. En Linux y
macOS, cbit limita al alumno al proyecto del examen y registra las compilaciones y los cierres.

### ¿cbit bloquea internet?

No. Con la opción "Cerrarlos", cbit cierra las ventanas de los navegadores y de los demás programas
que se abran, pero no corta la conexión de la computadora.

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

### ¿Se pueden cambiar los textos que ve el alumno?

Sí. En el `.cbitexam`, `id_label` define el nombre del campo de identificación y `delivery_note`
indica cómo entregar el archivo. Ver el [Anexo B](#anexo-b-el-archivo-cbitexam).

### ¿Cómo llegan las entregas al docente?

cbit deja el `.zip` en el Escritorio del alumno. La forma de entrega la define el docente: un campus
virtual, una memoria USB o una carpeta compartida. Lo recomendable es un medio que registre la hora y
no permita reemplazar el archivo.

### ¿Es compatible con los antivirus?

cbit no instala nada, no usa ganchos de teclado ni otras técnicas que los antivirus suelen bloquear,
y nunca cierra las ventanas de los antivirus de la lista del [Anexo A](#anexo-a-otros-programas).
En la prueba hecha en un laboratorio universitario, el antivirus no mostró ningún aviso y cbit cerró
los programas sin problemas.

## Anexo A. Otros programas

La opción "Otros programas" solo tiene efecto en Windows.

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

> [!TIP]
> Si el laboratorio usa otro programa que no debe cerrarse, conviene hacer antes una prueba con
> "Solo anotarlos" y revisar esa entrega: lo que aparece como "Se habría cerrado" es lo que cbit
> cerraría.

> [!NOTE]
> Un programa abierto como administrador no se puede cerrar desde cbit. En ese caso queda anotado
> como "No se pudo cerrar" y se ve al corregir.

## Anexo B. El archivo .cbitexam

El `.cbitexam` es un archivo de texto en formato TOML. Lo crea **Preparar examen**, pero también se
puede escribir a mano a partir de la plantilla [`exam-template.cbitexam`](exam-template.cbitexam).

| Campo | Contenido |
|---|---|
| `title` | Título del examen, por ejemplo "Primer parcial". |
| `subtitle` | Texto opcional debajo del título, por ejemplo el nombre de la materia. |
| `start`, `end` | Inicio y fin, en hora local de las computadoras: `"2027-04-20 19:00"`. |
| `project` | Carpeta del proyecto, junto al `.cbitexam`. |
| `id_label` | Nombre del campo de identificación ("DNI", "Legajo"). Vacío usa el texto por defecto. |
| `delivery_note` | Indicaciones para entregar, que el alumno ve al terminar. |
| `show_code` | `true` o `false`: si se muestra el código de entrega. |
| `watchdog` | Qué hacer con otros programas: `"close"`, `"simulate"` u `"off"` ([Anexo A](#anexo-a-otros-programas)). |
| `public_key` | Clave pública para cifrar el registro. |

> [!IMPORTANT]
> La clave pública siempre debe generarla cbit, porque sale de la frase. No se puede elegir una
> frase propia.

## Anexo C. Qué se revisa al corregir

Para cada alumno, el informe indica:

| Comprobación | Significado |
|---|---|
| Archivo del examen | El `.cbitexam` de la entrega es igual al original. |
| Registro | No falta ni se modificó ninguna línea del registro. |
| Archivos | El código es el mismo que tenía al terminar. |

También muestra el código de entrega, la hora de inicio y de fin, cuántos programas se cerraron y
cuántas veces compiló. Al desplegar el informe aparece el registro completo, con el código de cada
compilación.

Debajo, en rojo, aparecen los avisos:

- Archivos modificados mientras cbit estaba cerrado. **Ver los cambios** muestra las líneas
  agregadas y quitadas.
- Un inicio fuera de horario.
- Un examen que ya se había terminado en esa computadora: el alumno empezó de nuevo y volvió a
  entregar.
- Los minutos transcurridos después de la hora de fin.
- Un `.zip` que se descomprimió y se volvió a armar.
- Un nombre de archivo que no coincide con los datos escritos al terminar.
- Más de un cbit usado en el mismo examen (el registro anota la versión y la ubicación de cada uno).

Las líneas de un alumno anterior en la misma computadora aparecen atenuadas. Una entrega agregada
por error se puede **excluir**: queda tachada, no se cuenta ni se exporta, y sus archivos siguen en
el disco.

## Anexo D. Alcance y límites

cbit se ejecuta en la computadora del alumno y su código es abierto, por lo que nada de lo que
guarda en esa computadora puede considerarse secreto. Con esa limitación, el modo examen permite:

- Mantener al alumno dentro del proyecto y cerrar los programas que abra, sin entrar en conflicto
  con el antivirus de la computadora.
- Dejar constancia de lo que pasó durante el examen: programas cerrados, compilaciones con una copia
  del código, cierres y reaperturas de cbit y archivos modificados mientras cbit estaba cerrado.
- Comprobar que la entrega no se modificó **después** de terminar el examen.

Por sí solo no prueba que nada se haya modificado **durante** el examen. Las referencias que no se
pueden falsificar están fuera de la computadora del alumno: la copia original del `.cbitexam`, el
horario del examen, la hora en que la entrega llegó al campus virtual y la supervisión en el aula.

Límites conocidos:

- El cierre de otros programas solo funciona en Windows.
- Una persona con la clave pública y tiempo suficiente puede fabricar un registro falso completo
  antes de entregar. Borrar o editar líneas del registro, en cambio, queda a la vista.
- Sin permisos de administrador no es posible impedir ni registrar que el programa del alumno lea
  archivos fuera de la carpeta (por ejemplo, con `fopen`). Las copias del código que se guardan en
  cada compilación permanecen en el registro aunque el alumno borre ese código después.
