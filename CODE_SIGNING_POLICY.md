# Política de firma de código / Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io),
certificate by [SignPath Foundation](https://signpath.org).

## Qué se firma

- El instalador de Windows (`IngeCalc_<versión>_windows_x64-setup.exe`)
  publicado en las [releases](https://github.com/marcel1983/ingecalc/releases).

Las compilaciones de macOS y Linux no se firman con este certificado. Todas las
descargas llevan además una atestación de origen de GitHub y su suma SHA-256.

## Cómo se compila

- Solo se firman archivos compilados por GitHub Actions
  ([`release.yml`](.github/workflows/release.yml)) desde la rama `main` de este
  repositorio público, a partir de un tag `v*`.
- Nunca se firman compilaciones hechas en una computadora personal.
- El instalador contiene solo código de este repositorio y dependencias de
  código abierto declaradas en `Cargo.lock`, `package-lock.json` y
  [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

## Roles

| Rol | Personas |
|---|---|
| Autores (committers) y revisores | [Marcel](https://github.com/marcel1983) |
| Aprobadores de cada firma | [Marcel](https://github.com/marcel1983) |

Cada solicitud de firma la aprueba manualmente un aprobador en SignPath. Todos
los miembros usan autenticación multifactor en GitHub y en SignPath. Los cambios
de personas externas entran solo mediante pull requests revisados.

## Privacidad

Este programa no transfiere información a otros sistemas en red, salvo que el
usuario lo pida expresamente (por ejemplo, al abrir un enlace).

This program will not transfer any information to other networked systems
unless specifically requested by the user or the person installing or operating
it.

## Configuración (mantenedores)

1. Solicitar el proyecto en <https://signpath.org/apply>.
2. En SignPath, crear el proyecto `ingecalc`, la política `release-signing`
   (con aprobación manual y verificación de origen) y una configuración de
   artefacto:

   ```xml
   <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
     <zip-file>
       <pe-file path="*.exe">
         <authenticode-sign/>
       </pe-file>
     </zip-file>
   </artifact-configuration>
   ```

3. En GitHub, **Settings → Secrets and variables → Actions**:
   - secreto `SIGNPATH_API_TOKEN` (token de un usuario con rol *submitter*);
   - variable `SIGNPATH_ORGANIZATION_ID`;
   - opcionales: `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`,
     `SIGNPATH_ARTIFACT_CONFIGURATION_SLUG` (por defecto `ingecalc`,
     `release-signing`, `initial`).

Mientras `SIGNPATH_ORGANIZATION_ID` no exista, el workflow publica el instalador
sin firmar, como hasta ahora.
