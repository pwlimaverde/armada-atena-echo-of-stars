class_name TelaDaBatalha
extends Tela
## Pede uma luta, mostra o campo e o resultado que o servidor mandou.

signal luta_terminou

const SEGUNDOS_DO_AVISO: float = 5.0
## O botão passa por elas nesta ordem.
const VELOCIDADES: Array[float] = [1.0, 2.0, 0.5]
const TEXTOS_DAS_VELOCIDADES: Array[String] = ["VELOCIDADE_NORMAL", "VELOCIDADE_DOBRO", "VELOCIDADE_METADE"]

var _leitor: LeitorDaLuta
var _esperando: bool = false
## A do pedido desta tela. Resposta de outro pedido não serve.
var _chave_esperada: String = ""
var _relogio_do_aviso: Tween
var _velocidade: int = 0

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _campo: Campo = $Campo
@onready var _painel: Control = $Margem/Coluna/Painel
@onready var _vida_do_jogador: ProgressBar = $Margem/Coluna/Painel/Jogador/Vida
@onready var _vida_do_rival: ProgressBar = $Margem/Coluna/Painel/Rival/Vida
@onready var _nome_do_rival: Label = $Margem/Coluna/Painel/Rival/Nome
@onready var _tempo: Label = $Margem/Coluna/Painel/Tempo
@onready var _espaco: Control = $Margem/Coluna/Espaco
@onready var _aviso: Label = $Margem/Coluna/Aviso
@onready var _voltar: Button = $Margem/Coluna/Botoes/Voltar
@onready var _controles: Control = $Margem/Coluna/Botoes/Controles
@onready var _pausar: Button = $Margem/Coluna/Botoes/Controles/Pausar
@onready var _mudar_velocidade: Button = $Margem/Coluna/Botoes/Controles/Velocidade
@onready var _pular: Button = $Margem/Coluna/Botoes/Controles/Pular
@onready var _lutar: Button = $Margem/Coluna/Botoes/Lutar


func _ready() -> void:
	_servidor.luta_recebida.connect(_ao_receber_luta)
	_servidor.luta_falhou.connect(_ao_falhar)
	_campo.vida_da_nave_mae_mudou.connect(_ao_mudar_nave_mae)
	_campo.nave_mae_exposta.connect(_ao_ficar_exposta)
	_campo.terminou.connect(_ao_terminar)
	_lutar.pressed.connect(pedir_luta)
	_voltar.pressed.connect(pediu_voltar.emit)
	_pausar.pressed.connect(_ao_pausar)
	_mudar_velocidade.pressed.connect(_ao_mudar_velocidade)
	_pular.pressed.connect(_campo.pular)
	pedir_luta()


func _process(_delta: float) -> void:
	# Muda quando a tela gira e quando o aviso aparece.
	_campo.area = _espaco.get_global_rect()
	_tempo.text = tr("BATALHA_TEMPO") % floori(_campo.segundos())


func pedir_luta() -> void:
	_esperar(_servidor.treinar())


## Assiste de novo à luta que tem esta chave.
func repetir_luta(chave: String) -> void:
	_esperar(chave)
	_servidor.repetir_luta(chave)


func campo() -> Campo:
	return _campo


func aviso() -> String:
	return _aviso.text


func leitor() -> LeitorDaLuta:
	return _leitor


func vida_no_painel(do_rival: bool) -> float:
	return (_vida_do_rival if do_rival else _vida_do_jogador).value


func _esperar(chave: String) -> void:
	_esperando = true
	_chave_esperada = chave
	set_process(false)
	_campo.parar()
	_painel.hide()
	_controles.hide()
	_lutar.hide()
	_avisar(tr("BATALHA_PROCURANDO"))


func _ao_receber_luta(leitor_novo: LeitorDaLuta) -> void:
	# Resposta atrasada, de um pedido feito antes de sair da tela, não toma o lugar da luta nova.
	if not _esperando or leitor_novo.chave() != _chave_esperada:
		return
	_esperando = false
	_leitor = leitor_novo
	_nome_do_rival.text = "%s: %s" % [tr("BATALHA_RIVAL"), leitor_novo.apelido_do_rival()]
	_vida_do_jogador.value = 1.0
	_vida_do_rival.value = 1.0
	_avisar("")
	# A falha atrasada de outro pedido pode ter mostrado o botão.
	_lutar.hide()
	_painel.show()
	_pausar.text = tr("BATALHA_PAUSAR")
	_controles.show()
	_pausar.grab_focus()
	_campo.area = _espaco.get_global_rect()
	_campo.assistir(leitor_novo)
	set_process(true)


func _ao_falhar(chave: String, codigo: String, mensagem: String) -> void:
	# Sem chave, o pedido nem saiu do app.
	if not _esperando or (not chave.is_empty() and chave != _chave_esperada):
		return
	_avisar(mensagem if not mensagem.is_empty() else tr("ERRO_" + codigo.to_upper()))
	_mostrar_botao("BATALHA_TENTAR_DE_NOVO")


func _ao_pausar() -> void:
	_campo.pausar(not _campo.pausada())
	# O aviso que some muda a área, e a câmera saltaria na luta parada.
	if _relogio_do_aviso != null and _relogio_do_aviso.is_valid():
		if _campo.pausada():
			_relogio_do_aviso.pause()
		else:
			_relogio_do_aviso.play()
	_pausar.text = tr("BATALHA_RETOMAR" if _campo.pausada() else "BATALHA_PAUSAR")


func _ao_mudar_velocidade() -> void:
	_velocidade = (_velocidade + 1) % VELOCIDADES.size()
	_campo.mudar_velocidade(VELOCIDADES[_velocidade])
	_mudar_velocidade.text = tr(TEXTOS_DAS_VELOCIDADES[_velocidade])


func _ao_mudar_nave_mae(do_rival: bool, fracao: float) -> void:
	var barra: ProgressBar = _vida_do_rival if do_rival else _vida_do_jogador
	barra.value = fracao


func _ao_ficar_exposta(do_rival: bool) -> void:
	_avisar(tr("BATALHA_RIVAL_EXPOSTA" if do_rival else "BATALHA_VOCE_EXPOSTA"))
	_relogio_do_aviso = create_tween()
	_relogio_do_aviso.tween_interval(SEGUNDOS_DO_AVISO)
	_relogio_do_aviso.tween_callback(_avisar.bind(""))


func _ao_terminar() -> void:
	_controles.hide()
	_avisar(tr("RESULTADO_" + String(_leitor.resultado()).to_upper()))
	_mostrar_botao("BATALHA_LUTAR_DE_NOVO")
	luta_terminou.emit()


## Fica até o próximo aviso. O que some sozinho ganha um relógio depois.
func _avisar(texto: String) -> void:
	if _relogio_do_aviso != null:
		_relogio_do_aviso.kill()
	_aviso.text = texto
	# Vazio, ele devolve o espaço à luta.
	_aviso.visible = not texto.is_empty()


func _mostrar_botao(texto: String) -> void:
	_lutar.text = tr(texto)
	_lutar.show()
	_lutar.grab_focus()
