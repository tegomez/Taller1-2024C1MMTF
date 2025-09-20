# Taller de Programacion

## Presentación Entrega Intermedia
[Presentación](https://docs.google.com/presentation/d/e/2PACX-1vT0NsSV2YkZDAK9JXOPwhC8qvYRalSYTevlg7PWgU1Ews1IUG-nNa0sBiYoqZfnLNVKPoypg0PPRjR6/pub?start=false&loop=false&delayms=3000).

## Grupo
MMTF

Martin Alejandro Rosas 98535

Thiago Ezequiel Gomez 105027

## Como usar

Paso 1: Ir con una terminal a la carpeta mqtt-server y correr `cargo run` para levantar el server

Paso 2: Ir con otra terminal a la carpeta ui y correr `cargo run` para levantar la interfaz grafica

Paso 3: Ir con otra terminal a la carpeta camera y correr `cargo run` para levantar todas las camaras

Paso 4: Por cada dron que quieran levantar, ir con una terminal a la carpeta drone y correr `cargo run usuario contrasena`.
Tambien pueden correr varios drones en simultaneo con el comando `bash run_drones.sh`
En la carpeta drones/users.txt estan los usuarios validos para conexiones de drone.

Los 4 modulos tienen archivo de configuracion llamado config.txt