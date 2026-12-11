# Manual de IngeCalc

IngeCalc es un editor open source de hojas de cálculo técnico para ingeniería
civil, eléctrica, mecánica, hidráulica y otras disciplinas. Este manual describe
el flujo de trabajo, la sintaxis matemática, las unidades, la exportación y la
resolución de problemas.

![Espacio de trabajo de IngeCalc](assets/screenshots/ingecalc-workspace.png)

> **Ayuda integrada:** pulsa `F1` o el botón `?` de la barra superior para abrir
> el manual navegable dentro de la aplicación. La pestaña **Ayuda** incluye
> accesos directos a primeros pasos, atajos, referencia matemática y solución de
> problemas.

![Manual integrado de IngeCalc](assets/screenshots/ingecalc-help.png)

## Contenido

- [Requisitos](#requisitos)
- [Arranque rápido](#arranque-rápido)
- [Interfaz](#interfaz)
- [Documento y regiones](#documento-y-regiones)
- [Matemática](#matemática)
- [Unidades](#unidades)
- [Matrices y vectores](#matrices-y-vectores)
- [Cálculo simbólico](#cálculo-simbólico)
- [Control de flujo](#control-de-flujo)
- [Gráficos](#gráficos)
- [Datos de CSV y Excel](#datos-de-csv-y-excel)
- [Constantes](#constantes)
- [Exportación](#exportación)
- [Atajos](#atajos)
- [Solución de problemas](#solución-de-problemas)
- [Preguntas frecuentes](#preguntas-frecuentes)
- [Formato y compatibilidad](#formato-y-compatibilidad)
- [Limitaciones actuales](#limitaciones-actuales)

## Requisitos

- Rust stable (edición 2021).
- Node.js 24+ y npm.
- Linux: dependencias de Tauri 2 (WebKitGTK 4.1, librsvg, patchelf).
- Windows: Rust MSVC, Visual Studio Build Tools 2022 y WebView2.
- macOS: Xcode Command Line Tools y Rust; los DMG se generan en CI.
- MiKTeX o TeX Live: opcional, necesario para el PDF vectorial.

### Dependencias Linux (Debian/Ubuntu)

```bash
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev \
  libappindicator3-dev \
  librsvg2-dev \
  patchelf \
  build-essential \
  curl \
  file \
  libssl-dev
```

### Windows

```powershell
winget install Rustlang.Rustup
rustup default stable-x86_64-pc-windows-msvc
npm install
npm run tauri dev
```

Si el perfil de Windows está restringido, se puede redirigir el perfil de
WebView2 y el diario de autosave:

```powershell
$env:INGECALC_WEBVIEW_DATA_DIR = "D:\ruta\escribible\ingecalc-webview2"
$env:INGECALC_DRAFT_DIR = "D:\ruta\escribible\ingecalc-draft"
npm run tauri dev
```

Las variables antiguas `MATHDOC_WEBVIEW_DATA_DIR` y `MATHDOC_DRAFT_DIR` siguen
aceptándose como compatibilidad.

## Arranque rápido

```bash
npm install
npm run tauri dev
```

Solo frontend:

```bash
npm run dev
```

Compilación de escritorio:

```bash
npm run tauri build
```

## Interfaz

La barra superior agrupa los comandos en pestañas:

- **Inicio:** portapapeles, regiones, documento y recálculo.
- **Insertar:** regiones, encabezado/pie, funciones, unidades y constantes.
- **Página:** tamaño, márgenes, unidades de resultado, números, zoom y vista.
- **Fórmulas:** asignación `:=`, panel lateral y catálogos matemáticos.
- **Exportar:** LaTeX, ODT, PDF raster y PDF vectorial.
- **Ayuda:** manual, primeros pasos, atajos, problemas y acerca de IngeCalc.

El **panel lateral de fórmulas** permite buscar e insertar funciones,
operadores, símbolos, unidades y gráficos en la región activa. Se puede mostrar
u ocultar desde la barra superior o desde **Fórmulas**.

La **barra de estado** muestra el estado del documento, el tema, el idioma de la
interfaz y el acceso rápido a la ayuda.

## Documento y regiones

- Cada documento `.smj` contiene páginas de tamaño A4 o Carta.
- Haz clic en una zona vacía para colocar el cursor de inserción; empieza a
  escribir para crear una región matemática en esa posición. Arrastra sobre el
  fondo para seleccionar varias regiones.
- Con el cursor de inserción sobre la hoja, `Enter` desplaza el contenido
  inferior hacia abajo y `Backspace` lo desplaza hacia arriba si hay espacio.
- `Enter` dentro de una región matemática crea otra región debajo y mueve el
  cursor a ella.
- Las regiones matemáticas y de texto se ajustan a su contenido, respetan los
  márgenes y refluyen hacia abajo o hacia otra página cuando no caben.
- Las cajas vacías se eliminan al perder el foco.
- La barra superior permite mover, fijar, duplicar y eliminar regiones.
- El botón **▾**, junto a **Abrir**, muestra los últimos 8 documentos abiertos.
- Si hay cambios sin guardar, aparece un **●** junto al nombre de IngeCalc. Al
  crear un documento nuevo, abrir otro o cerrar la ventana se muestra **Guardar /
  Descartar / Cancelar**.
- El botón **Errores (N)** y el contador **N con error** llevan a la siguiente
  fórmula con error.
- El botón **👁**, junto a **📌**, oculta o muestra las respuestas automáticas en
  verde. Las regiones que terminan en `=` conservan su resultado.
- `Ctrl+clic` añade o quita regiones de la selección; `Ctrl+D` duplica.
- `Ctrl+Z` y `Ctrl+Y` deshacen y rehacen. Dentro de una fórmula solo afectan a
    esa fórmula. Un arrastre o redimensionado cuenta como una sola operación.
- `Tab` y `Shift+Tab` recorren las fórmulas.

### Borrador y versiones

- El borrador actual se guarda automáticamente cada 1,2 s.
- Cada 5 minutos se crea una instantánea; se conservan las últimas 10.
- La pancarta de recuperación ofrece **Versiones** para volver a una copia
  anterior.

### Páginas

- `+ Página` añade una página al final; las flechas la reordenan.
- **Página → Página…** ajusta tamaño, márgenes, encabezado y pie.
- El token `{page}` se sustituye por el número de página.
- **Página → Opciones** controla la cuadrícula y el ajuste a una rejilla de 20 px.
- La cuadrícula no se imprime.

### Texto enriquecido

- Selecciona una región de texto para mostrar la barra de formato.
- Incluye negrita, cursiva, subrayado, encabezado, listas, color, tamaño,
  fuente, tablas y enlaces.
- El botón **ƒx** inserta matemática inline con KaTeX.
- El corrector ortográfico usa diccionarios Hunspell para español, inglés,
  francés, hindi y árabe. Las marcas no se guardan en el HTML ni se imprimen.

## Matemática

### Variables y funciones

```text
x := 3
f(t) := t^2
f(x) + 1
```

- Las definiciones se evalúan por dependencias, no por orden de aparición.
- Un nombre solo puede definirse una vez.
- No hay ámbitos anidados ni recursión; los ciclos se reportan como error.
- El valor absoluto se puede escribir como `abs(x)` o `|x|`; la paleta inserta
  `|x|`. La parte entera y el techo aceptan `floor(x)`/`⌊x⌋` y `ceil(x)`/`⌈x⌉`.
- Los subíndices de varias letras se conservan como un solo nombre: `p_{y2}`
  se evalúa como `p_y2`.

### Autocompletado

Al escribir el comienzo de una variable, función, constante u operador aparece
un menú agrupado. Si el nombre no existe, se sugiere `nombre :=`; si ya existe,
solo se ofrece para usarlo. Las funciones definidas sugieren primero `f(...) =`.

- `↑`/`↓`: navegar.
- `Tab` o clic: insertar.
- `Enter` sin navegación: cerrar el menú sin autocorregir.
- `Ctrl+Espacio`: abrir el catálogo completo.
- `Esc`: cerrar.

La entrada es literal: no se aplican conversiones automáticas como `Re → ℜ` o
`alpha → α`. Los símbolos se insertan desde la paleta o el autocompletado.

### Unidades

```text
d := 2"m" + 30"cm"
t := 2"s"
v := d/t
T := 20"°C" + 5"K"
```

- Se admiten unidades SI, imperiales y localizadas.
- Las unidades SI de uso técnico aceptan prefijos de `p` a `G`: `kN`, `MN`,
  `kPa`, `MPa`, `GPa`, `kN·m` (también `kNm`), `kJ`, `kW`, `mA`, `µs` (o `us`),
  `nm`, `dm`… También están la tonelada `t` y la tonelada fuerza `tf`.
- La suma y la resta convierten a la unidad de la izquierda.
- La multiplicación y la división combinan dimensiones.
- **Página → Unidades…** permite elegir el sistema de resultados, personalizar
  magnitudes o conservar las unidades originales.
- El sistema **Estructural** muestra fuerzas en kN, momentos en kN·m, cargas
  lineales en kN/m, presiones en kPa y pesos específicos en kN/m³. Si un
  resultado ya está en una unidad estructural habitual (`N`, `tf`, `MPa`,
  `N/mm²`, `kN/m²`, `mm`, `cm⁴`…) se respeta: una tensión en MPa sigue en MPa.
  En **Métrico (SI)** el mismo momento aparece en J. Los documentos nuevos
  empiezan en **Estructural**; los existentes conservan su sistema.
- Las unidades propias deben ser lineales:

```text
unit("mi_pulgada") := 2.54 cm
unit("mi_pie") := 12 mi_pulgada
0"cm" + 1"mi_pie"
```

### Matrices y vectores

```text
A := [1,2;3,4]
B := [2,0;1,2]
A*B
det(A)
A^-1
A[2,1]
identity(3)
solve([2,1;1,3],[1;2])
```

La indexación es 1-based. En un vector (una fila o una columna) un solo índice
devuelve el elemento: `[10;20;30][2]` da `20`. En una matriz de varias filas y
columnas, `A[i]` devuelve la fila `i`. También están disponibles `range`, `matrix`, `resize`,
`reshape`, `flatten`, `size`, `row`, `col`, `augment`, `stack`, `minor`,
`vminor`, `cofactor`, `dot`, `cross`, `norm`, `lu`, `qr`, `rank`, `rref` y
`eigenvalues`.

### Cálculo simbólico

```text
simplify(x + 0 + x)
expand((x+1)^2)
factor(x^2 - 4)
diff(x^3 + 2*x, x)
integrate(x^2, x)
integral(sin(x), x, 0, pi)
solve(x^2 - 5*x + 6, x)
polyroots([1, 0, 1])
```

El motor simbólico cubre simplificación, expansión, factorización, sustitución,
derivadas, primitivas elementales, integrales definidas numéricas, ecuaciones y
raíces. No pretende sustituir a un CAS completo.

### Control de flujo

```text
if(x > 0, 1, 0)
for(i, 1, 10, i^2)
for(v, [1,2,3], v^2)
sum(i, 1, 100, i)
product(i, 1, 5, i)
line(x := 0, while(x < 5, x := x + 1), x)
trace("valor", x^2)
error("mensaje")
```

Los bucles tienen un límite de 100 000 iteraciones.

### Gráficos

Cada serie de una región `plot` puede ser:

- explícita: `sin(x)`;
- paramétrica: `x(t)=cos(t)`, `y(t)=sin(t)`;
- implícita: `x^2+y^2-4`;
- superficie 3D: `z=f(x,y)` con dominios X/Y, rotación y zoom;
- con unidades: `x * 1 m` conserva la unidad en el eje Y.

## Datos de CSV y Excel

Un documento puede guardar tablas leídas de archivos `.csv`, `.tsv`, `.txt`,
`.xlsx`, `.xlsm`, `.xls` y `.ods`. La tabla se copia dentro del `.smj`: el
documento sigue calculando aunque el archivo original se mueva o falte, y se
puede volver a leer cuando el archivo cambia.

En la aplicación, **Insertar → + Datos** abre el diálogo de importación:
eliges el archivo, el nombre de la tabla y, en hojas de cálculo, la hoja y el
rango. La vista previa muestra los nombres de variable de cada columna antes de
insertar la tabla en la página. Si el archivo cambia, la tabla muestra **El
archivo cambió** y el botón **Actualizar** lo vuelve a leer. **Filas visibles**
controla cuántas filas aparecen en la página y en las exportaciones (LaTeX,
ODT, Excel y PDF).

También se puede importar desde la CLI:

```bash
ingecalc import-data calculo.smj datos/vigas.csv --name vigas
ingecalc import-data calculo.smj cargas.xlsx --name cargas --sheet Cargas --range B2:E40
ingecalc refresh-data calculo.smj
```

Con la tabla `vigas` de `examples/datos/vigas.csv`:

| Viga | Luz (m) | Carga (kN/m) |
|---|---:|---:|
| V-101 | 4,50 | 12,5 |
| V-102 | 6,00 | 18,0 |

las fórmulas pueden usar:

```text
vigas                      matriz con las columnas numéricas
vigas_Luz                  vector de la columna "Luz (m)"
vigas_Carga[2]             segundo valor de la columna "Carga (kN/m)"
n := length(vigas_Luz)
M := for(i, 1, n, vigas_Carga[i]*vigas_Luz[i]^2/8)
```

- El nombre de la tabla lleva letras y números, empezando por una letra.
- El nombre de cada columna sale de su encabezado sin tildes ni espacios:
  `Luz libre (m)` da `vigas_LuzLibre`. Una columna sin encabezado se llama
  `C1`, `C2`, …
- La primera fila es el encabezado si solo tiene texto. Una segunda fila de
  texto con unidades (`kN`, `m`) se toma como fila de unidades.
- En CSV se detecta el separador `,`, `;` o tabulador. Con `;` o tabulador se
  acepta la coma decimal (`12,5`) y el punto de miles (`1.234,5`, y también
  `1.500` cuando la columna tiene comas decimales o todos sus números con punto
  van en grupos de tres; `5.2` o `0.125` siguen siendo decimales).
- En hojas de cálculo se usa la primera hoja salvo que se indique `--sheet`, y
  se leen los valores calculados de las fórmulas tal como Excel los guardó.
- Las columnas con texto se guardan, pero todavía no están disponibles en las
  fórmulas. Una celda vacía en una columna de números es un dato que falta
  (`NaN`): `sum`, `mean`, `max`, `min`, `median`, `stdev`, `count` e `interp`
  la omiten, como Excel; un índice o `lookup` que pida ese dato da un error.
- `(T)` y `(C)` en un encabezado no se toman como unidades (serían tesla y
  culombio, cuando suelen ser toneladas y grados Celsius); escribe `(t)`,
  `(tf)` o `(degC)` para que la columna lleve unidad.

#### Unidades de las columnas

Si el encabezado trae una unidad que IngeCalc conoce (`Luz (m)`,
`Carga [kN/m]`, `Tensión (MPa)`, `Área (cm²)`, `N/mm2`), el vector de esa
columna lleva la unidad y los cálculos la arrastran:

```text
vigas_Luz                  [4.5; 6; 5.25; 3.75] m
vigas_Luz[2]               6 m
M := for(i, 1, n, vigas_Carga[i]*vigas_Luz[i]^2/8)    resultado en kN·m
max(M)                     81 kN·m
vigas_Luz/(1 m)            el mismo vector sin unidad
```

- `length`, `size`, `max`, `min`, `sum`, `mean`, `median`, `stdev`, `cumsum`,
  `sort`, `pick`, `filter`, `lookup` e `interp` conservan la unidad; `var` da
  la unidad al cuadrado.
- Las condiciones comparan con unidades: `find(x, vigas_Luz, x > 5 m)`.
  Comparar con un número sin unidad da error, para no mezclar metros con
  milímetros sin darse cuenta.
- Sumar vectores con unidades distintas da error; multiplicar o dividir por un
  número o una cantidad combina las unidades.
- Las funciones de matrices que no tienen sentido con unidades (`inv`, `det`,
  potencias…) piden quitar la unidad antes: `v/(1 m)`.
- Una unidad desconocida (`uds`, `%`) deja la columna como números sin unidad.
  La matriz completa de la tabla (`vigas`) mezcla columnas, así que no lleva
  unidades.
- Con el sistema de resultados **Estructural** (el de los documentos nuevos)
  los momentos salen en kN·m. En **Métrico (SI)** se pasan a unidades SI base
  y un momento en kN·m se muestra en J.

### Funciones para procesar datos

Trabajan sobre vectores (una fila o una columna), como las columnas
importadas. Cada una tiene también un nombre en español.

| Función | Alias | Resultado |
|---|---|---|
| `max(v)`, `min(v)` | `maximo`, `minimo` | Máximo y mínimo del vector |
| `mean(v)` | `promedio` | Media aritmética |
| `median(v)` | `mediana` | Mediana |
| `stdev(v)`, `var(v)` | `desvest` | Desviación estándar y varianza muestrales |
| `cumsum(v)` | `sumaacumulada` | Suma acumulada |
| `filter(x, v, condición)` | `filtrar` | Elementos que cumplen la condición |
| `find(x, v, condición)` | `buscarindices` | Posiciones que cumplen la condición |
| `count(x, v, condición)` | `contar` | Cuántos elementos la cumplen |
| `pick(v, posiciones)` | `elegir` | Elementos en esas posiciones |
| `lookup(valor, claves, resultados)` | `buscar` | Resultado donde la clave es igual al valor |
| `vlookup(valor, tabla, columna)` | `buscarv` | Como BUSCARV exacto: busca en la primera columna |
| `interp(x, xs, ys)` | `interpolar` | Interpolación lineal; `xs` creciente |
| `interp2(x, y, xs, ys, tabla)` | `interpolar2` | Interpolación bilineal en una tabla de doble entrada |

```text
largas := find(x, vigas_Luz, x > 5 m)     posiciones de las vigas de más de 5 m
pick(vigas_Carga, largas)                 cargas de esas vigas
count(x, M, x > 50 kN*m)                  cuántos momentos superan 50 kN·m
k := interp(5, [3;4;6;8], [0.80;0.85;0.92;1.00])
momento(w, L) := line(M := w*L^2/8, M)    función de varias líneas
```

- La condición usa la variable del primer argumento, que solo existe dentro de
  la función.
- `filter` y `find` dan error si ningún elemento cumple la condición; `count`
  devuelve 0.
- `lookup`, `vlookup`, `interp` e `interp2` dan error si el valor no está en la
  tabla o queda fuera de su rango: nunca extrapolan.
- Para funciones de varios pasos usa `line(...)`: cada `:=` dentro de `line`
  crea una variable local.

## Constantes

**Fórmulas → Constantes…** abre el catálogo de constantes físicas y de
materiales. Las constantes propias se guardan en el documento y se evalúan antes
que las regiones.

## Exportación

- **LaTeX:** documento `.tex` con resultados calculados.
- **ODT:** fórmulas como objetos Math embebidos, tablas, imágenes y encabezado/pie.
- **Excel:** libro `.xlsx` con una hoja **Documento** formateada y una hoja
  **Cálculos** con fórmulas reales editables. Si el documento calcula vectores
  o matrices, una hoja **Resultados** los pone en columnas, y cada tabla
  importada se copia en una hoja **Datos <nombre>**.
- **Resultados CSV:** los vectores y matrices definidos con `:=` como columnas
  (una matriz `M` da `M[:,1]`, `M[:,2]`…; si tienen unidad va en el
  encabezado, como `M (kN·m)`), con separador `;`, coma decimal y
  codificación UTF-8, como los abre Excel en español. Desde la CLI:
  `ingecalc export calculo.smj csv resultados.csv`.
- **PDF raster:** KaTeX + html2canvas + jsPDF; texto no seleccionable.
- **PDF vectorial:** LaTeX/MiKTeX; requiere un motor externo.
- **PNG/SVG:** gráficos 2D.

En la hoja **Cálculos**, la columna D contiene la fórmula real que Excel
recalcula al editar los valores; la columna C muestra la fórmula equivalente.
Las expresiones con unidades o funciones no traducibles conservan el valor
calculado y su unidad.

El motor LaTeX se busca en este orden:

1. `INGECALC_LATEX_ENGINE` (o `MATHDOC_LATEX_ENGINE` como compatibilidad).
2. `xelatex`, `lualatex` o `pdflatex` en `PATH`.
3. Rutas habituales de MiKTeX en Windows.

## Atajos

| Atajo | Acción |
|---|---|
| `Ctrl+N` | Nuevo documento |
| `Ctrl+O` | Abrir |
| `Ctrl+S` | Guardar |
| `Ctrl+P` | Imprimir |
| `Ctrl+Z` / `Ctrl+Y` | Deshacer / rehacer |
| `Ctrl+D` | Duplicar selección |
| `F9` | Recalcular |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom |
| `Ctrl` + rueda | Zoom |
| `Tab` / `Shift+Tab` | Navegar regiones o fórmulas |

## Solución de problemas

### No aparece el motor LaTeX

Instala MiKTeX o TeX Live y comprueba que `xelatex`, `lualatex` o `pdflatex`
estén en `PATH`. También puedes definir la ruta exacta:

```powershell
$env:INGECALC_LATEX_ENGINE = "C:\ruta\a\xelatex.exe"
```

La variable antigua `MATHDOC_LATEX_ENGINE` sigue aceptándose.

### Una fórmula no evalúa

- Comprueba que todas las variables estén definidas.
- Recuerda que cada nombre admite una sola definición.
- Revisa que las unidades sean compatibles.
- Usa `F9` o **Recalcular** después de cambiar una definición.
- Si el error menciona un símbolo desconocido, crea el nombre con `nombre := valor`.

### Una caja no cabe o se solapa

Las cajas respetan los márgenes y refluyen hacia abajo. Si una caja fijada bloquea
el movimiento, se traslada a la página siguiente. Puedes liberar posiciones con
el botón de fijar o desde **Página → Opciones**.

### No veo el borrador anterior

El identificador de la aplicación cambió a `org.ingecalc.app`, por lo que
WebView2 usa un directorio de datos nuevo. Los borradores de la etapa anterior
no se migran automáticamente. Puedes recuperar el documento desde su archivo
`.smj` original.

Las versiones del borrador se guardan cada 5 minutos y solo aparecen cuando hay
un borrador recuperable. Si no ves **Versiones**, abre primero la pancarta de
recuperación.

### No encuentro un archivo reciente

El menú **▾** conserva los últimos 8 documentos abiertos. Si falta uno, vuelve
a abrirlo con **Abrir** (`Ctrl+O`); al abrirlo o guardarlo volverá a la lista.

### El PDF raster no permite seleccionar texto

El PDF raster es una imagen de alta calidad. Para texto vectorial y seleccionable,
usa **PDF LaTeX** y configura un motor LaTeX.

### El autocompletado no inserta

Navega con `↑`/`↓` y pulsa `Tab`, o haz clic en la sugerencia. `Enter` sin
navegación solo cierra el menú, sin autocorregir el texto.

### El corrector ortográfico no muestra sugerencias

Comprueba el idioma del documento en **Página → Página…** o en la barra de la
región de texto. El chino simplificado está disponible en la interfaz, pero no
usa Hunspell.

### IngeCalc se cierra al arrancar en Windows

Si el Visor de eventos muestra un fallo en `NahimicOSD.dll`, el problema proviene
del overlay de audio Nahimic / Alienware Sound Center, no de IngeCalc.

En equipos con Nahimic, IngeCalc solicita UAC, detiene temporalmente
`NahimicService`, abre la aplicación y lo reactiva después. Esto evita que la DLL
se inyecte en el proceso durante el arranque.

Si cancelas el UAC, la aplicación no se abrirá. Para evitar el aviso en cada
arranque:

- desactiva el **Sound Tracker / overlay** de Nahimic; o
- detén `NahimicService` antes de abrir IngeCalc; o
- renombra `NahimicOSD.dll` a `.bak` con permisos de administrador.

La última opción solo desactiva el overlay gráfico; el audio principal de Nahimic
sigue funcionando. Una actualización de Dell/Nahimic puede restaurar el archivo.

## Preguntas frecuentes

### ¿IngeCalc puede redefinir una variable?

No. Cada nombre tiene una sola definición para evitar dependencias ambiguas. Si
necesitas otro valor, usa un nombre distinto.

### ¿Puedo usar varias unidades en la misma fórmula?

Sí. Las operaciones convierten y simplifican dimensiones. El sistema de resultados
se elige en **Página → Unidades…**.

### ¿Los documentos antiguos siguen funcionando?

Sí. El cargador acepta `mathdoc-json` y migra el documento a `ingecalc-json` al
guardarlo.

### ¿Dónde se guarda el borrador?

En el directorio de datos de la aplicación. En entornos restringidos puedes usar
`INGECALC_DRAFT_DIR`.

### ¿Cómo abro la ayuda?

Pulsa `F1`, el botón `?` de la barra superior o la pestaña **Ayuda**.

### ¿Puedo exportar sin instalar LaTeX?

Sí. El PDF raster y la exportación a LaTeX/ODT funcionan sin un motor LaTeX. Para
compilar el PDF vectorial necesitas MiKTeX o TeX Live.

## Formato y compatibilidad

Los documentos usan JSON con extensión `.smj`:

```json
{
  "format": "ingecalc-json",
  "version": 1
}
```

IngeCalc escribe `ingecalc-json`. El cargador también acepta documentos antiguos
con `mathdoc-json` y los migra al formato actual al guardarlos.

## Limitaciones actuales

- Una sola definición por nombre; sin ámbitos anidados ni recursión.
- Una matriz tiene una sola unidad para todos sus elementos; no admite
  cantidades heterogéneas.
- Unidades propias lineales, sin offsets.
- Racionales con enteros de 64 bits; complejos con funciones básicas.
- El motor simbólico es acotado y no cubre todas las transformaciones de un CAS.
- En LaTeX/ODT las regiones conservan contenido y orden, pero no posiciones
  absolutas.
- La matemática inline en ODT se exporta como texto ASCII por compatibilidad.
- El PDF raster no tiene texto seleccionable; para texto vectorial usa LaTeX.
- El diálogo de impresión depende de WebView2/WebKitGTK.
- El desbordamiento de texto mueve la caja completa; el corte por párrafos con
  continuación en la página siguiente sigue pendiente.
