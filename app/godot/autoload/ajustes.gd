extends Node
## O que o jogador escolheu neste aparelho. Fica em `user://` e não depende da conta.

const ARQUIVO: String = "user://ajustes.cfg"

var com_som: bool = true:
	set(valor):
		com_som = valor
		_guardar()
		AudioServer.set_bus_mute(0, not valor)
## Clarões e explosões mais fracos (RQ06).
var reduzir_claroes: bool = false:
	set(valor):
		reduzir_claroes = valor
		_guardar()

var _lendo: bool = false


func _ready() -> void:
	var arquivo: ConfigFile = ConfigFile.new()
	# Sem arquivo, ou com ele estragado, vale o padrão.
	if arquivo.load(ARQUIVO) != OK:
		return
	_lendo = true
	com_som = arquivo.get_value("jogo", "com_som", true) == true
	reduzir_claroes = arquivo.get_value("jogo", "reduzir_claroes", false) == true
	_lendo = false


func _guardar() -> void:
	if _lendo:
		return
	var arquivo: ConfigFile = ConfigFile.new()
	arquivo.set_value("jogo", "com_som", com_som)
	arquivo.set_value("jogo", "reduzir_claroes", reduzir_claroes)
	# Se não der para gravar, a escolha vale até fechar o jogo.
	arquivo.save(ARQUIVO)
