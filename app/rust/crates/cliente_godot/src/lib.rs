//! Extensão do Godot. Só converte e repassa: a lógica está em `cliente_nucleo`.

mod academia;
mod campanha;
mod cliente;
mod evolucao;
mod leitor;
mod oficina;
mod placas;

use godot::prelude::*;

struct ClienteGodot;

// SAFETY: é o ponto de entrada que o gdext exige, sem código próprio na carga.
#[gdextension]
unsafe impl ExtensionLibrary for ClienteGodot {}
