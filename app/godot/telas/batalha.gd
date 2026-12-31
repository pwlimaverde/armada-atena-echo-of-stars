class_name TelaDaBatalha
extends Control
## Pede uma luta, mostra o campo e o resultado que o servidor mandou.

signal luta_terminou

var _leitor: LeitorDaLuta

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _campo: Campo = $Campo
@onready var _painel: Control = $Margem/Coluna/Painel
@onready var _vida_do_jogador: ProgressBar = $Margem/Coluna/Painel/Jogador/Vida
@onready var _vida_do_rival: ProgressBar = $Margem/Coluna/Painel/Rival/Vida
@onready var _nome_do_rival: Label = $Margem/Coluna/Painel/Rival/Nome
@onready var _tempo: Label = $Margem/Coluna/Painel/Tempo
@onready var _aviso: Label = $Margem/Coluna/Aviso
@onready var _botao: Button = $Margem/Coluna/Botao


func _ready() -> void:
	_servidor.luta_recebida.connect(_ao_receber_luta)
	_servidor.luta_falhou.connect(_ao_falhar)
	_campo.vida_da_nave_mae_mudou.connect(_ao_mudar_nave_mae)
	_campo.terminou.connect(_ao_terminar)
	_botao.pressed.connect(pedir_luta)
	pedir_luta()


func _process(_delta: float) -> void:
	_tempo.text = tr("BATALHA_TEMPO") % floori(_campo.segundos())


func pedir_luta() -> void:
	_esperar()
	_servidor.treinar()


## Assiste de novo à luta que tem esta chave.
func repetir_luta(chave: String) -> void:
	_esperar()
	_servidor.repetir_luta(chave)


func campo() -> Campo:
	return _campo


func leitor() -> LeitorDaLuta:
	return _leitor


func _esperar() -> void:
	set_process(false)
	_campo.parar()
	_painel.hide()
	_botao.hide()
	_aviso.text = tr("BATALHA_PROCURANDO")


func _ao_receber_luta(leitor_novo: LeitorDaLuta) -> void:
	_leitor = leitor_novo
	_nome_do_rival.text = "%s: %s" % [tr("BATALHA_RIVAL"), leitor_novo.apelido_do_rival()]
	_vida_do_jogador.value = 1.0
	_vida_do_rival.value = 1.0
	_aviso.text = ""
	_painel.show()
	_campo.assistir(leitor_novo)
	set_process(true)


func _ao_falhar(codigo: String, mensagem: String) -> void:
	_aviso.text = mensagem if not mensagem.is_empty() else tr("ERRO_" + codigo.to_upper())
	_mostrar_botao("BATALHA_TENTAR_DE_NOVO")


func _ao_mudar_nave_mae(do_rival: bool, fracao: float) -> void:
	var barra: ProgressBar = _vida_do_rival if do_rival else _vida_do_jogador
	barra.value = fracao


func _ao_terminar() -> void:
	_aviso.text = tr("RESULTADO_" + String(_leitor.resultado()).to_upper())
	_mostrar_botao("BATALHA_LUTAR_DE_NOVO")
	luta_terminou.emit()


func _mostrar_botao(texto: String) -> void:
	_botao.text = tr(texto)
	_botao.show()
	_botao.grab_focus()
