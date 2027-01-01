class_name TelaDaBatalha
extends Tela
## Pede uma luta, apresenta o rival, mostra o campo e quem o servidor disse que venceu.

## Depois da apresentação do rival, com o campo pronto.
signal luta_comecou(leitor: LeitorDaLuta)
signal luta_terminou

const SEGUNDOS_DO_AVISO: float = 5.0
const SEGUNDOS_DA_APRESENTACAO: float = 3.0
## Recusas em que tentar de novo não adianta, porque falta montar a frota.
const SEM_FROTA: Array[String] = ["naves_faltando", "sem_formacao_ativa", "vaga_vazia"]
## O botão passa por elas nesta ordem.
const VELOCIDADES: Array[float] = [1.0, 2.0, 0.5]
const TEXTOS_DAS_VELOCIDADES: Array[String] = ["VELOCIDADE_NORMAL", "VELOCIDADE_DOBRO", "VELOCIDADE_METADE"]

var _leitor: LeitorDaLuta
var _esperando: bool = false
## A do pedido desta tela. Resposta de outro pedido não serve.
var _chave_esperada: String = ""
var _relogio_do_aviso: Tween
var _velocidade: int = 0
var _relogio_da_apresentacao: Tween
## O que o botão grande faz agora.
var _acao: Callable

@onready var _servidor: ClienteDoJogo = Servidor
@onready var _campo: Campo = $Campo
@onready var _painel: Control = $Margem/Coluna/Painel
@onready var _vida_do_jogador: ProgressBar = $Margem/Coluna/Painel/Jogador/Vida
@onready var _vida_do_rival: ProgressBar = $Margem/Coluna/Painel/Rival/Vida
@onready var _nome_do_rival: Label = $Margem/Coluna/Painel/Rival/Nome
@onready var _tempo: Label = $Margem/Coluna/Painel/Tempo
@onready var _apresentacao: Control = $Margem/Coluna/Apresentacao
@onready var _rival: Label = $Margem/Coluna/Apresentacao/Nome
@onready var _nivel_do_rival: Label = $Margem/Coluna/Apresentacao/Nivel
@onready var _motivo: Label = $Margem/Coluna/Apresentacao/Motivo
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
	_lutar.pressed.connect(func() -> void: _acao.call())
	_voltar.pressed.connect(pediu_voltar.emit)
	_pausar.pressed.connect(_ao_pausar)
	_mudar_velocidade.pressed.connect(_ao_mudar_velocidade)
	_pular.pressed.connect(_campo.pular)
	pedir_luta()


func _process(_delta: float) -> void:
	# Muda quando a tela gira e quando o aviso aparece.
	_campo.area = _espaco.get_global_rect()
	_tempo.text = tr("BATALHA_TEMPO") % floori(_campo.segundos())


func com_barra() -> bool:
	return false


func pedir_luta() -> void:
	_esperar(_servidor.lutar())


func treinar() -> void:
	_servidor.escolher_arena(false)
	pedir_luta()


## Assiste de novo à luta que tem esta chave.
func repetir_luta(chave: String) -> void:
	_esperar(chave)
	_servidor.repetir_luta(chave)


## Nome, nível e motivo da escolha do rival. Vazia fora da apresentação.
func apresentacao() -> PackedStringArray:
	if not _apresentacao.visible:
		return []
	return [_rival.text, _nivel_do_rival.text, _motivo.text]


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
	_parar_apresentacao()
	_painel.hide()
	_controles.hide()
	_lutar.hide()
	_avisar(tr("BATALHA_PROCURANDO"))


func _ao_receber_luta(leitor_novo: LeitorDaLuta) -> void:
	# Resposta atrasada, de um pedido feito antes de sair da tela, não toma o lugar da luta nova.
	if not _esperando or leitor_novo.chave() != _chave_esperada:
		return
	_esperando = false
	_avisar("")
	# O rival da lição e o da missão já foram mostrados, e a primeira luta não espera.
	if leitor_novo.licao() > 0 or leitor_novo.missao() > 0:
		_comecar(leitor_novo)
		return
	_rival.text = leitor_novo.apelido_do_rival()
	_nivel_do_rival.text = leitor_novo.nivel_do_rival()
	_motivo.text = leitor_novo.motivo_do_rival()
	_espaco.hide()
	_apresentacao.show()
	_mostrar_botao("BATALHA_COMECAR", _comecar.bind(leitor_novo))
	_relogio_da_apresentacao = create_tween()
	_relogio_da_apresentacao.tween_interval(SEGUNDOS_DA_APRESENTACAO)
	_relogio_da_apresentacao.tween_callback(_comecar.bind(leitor_novo))


func _parar_apresentacao() -> void:
	if _relogio_da_apresentacao != null:
		_relogio_da_apresentacao.kill()
	_apresentacao.hide()
	_espaco.show()


func _comecar(leitor_novo: LeitorDaLuta) -> void:
	_parar_apresentacao()
	_leitor = leitor_novo
	_nome_do_rival.text = "%s: %s" % [tr("BATALHA_RIVAL"), leitor_novo.apelido_do_rival()]
	_vida_do_jogador.value = 1.0
	_vida_do_rival.value = 1.0
	_lutar.hide()
	_painel.show()
	_pausar.text = tr("BATALHA_PAUSAR")
	_controles.show()
	_pausar.grab_focus()
	if _guiada():
		_avisar(tr("GUIA_NAVES"))
	_campo.area = _espaco.get_global_rect()
	_campo.assistir(leitor_novo)
	set_process(true)
	luta_comecou.emit(leitor_novo)


func _ao_falhar(chave: String, codigo: String, mensagem: String) -> void:
	# Sem chave, o pedido nem saiu do app.
	if not _esperando or (not chave.is_empty() and chave != _chave_esperada):
		return
	_avisar(_texto_da_falha(codigo, mensagem))
	if codigo == "premios_do_dia_encerrados":
		_mostrar_botao("RESULTADO_TREINAR", treinar)
	elif codigo in SEM_FROTA:
		_mostrar_botao("INICIO_FROTA", pediu_troca.emit.bind(Nome.FROTA))
	elif codigo == "arena_fechada":
		_mostrar_botao("ACADEMIA_IR", pediu_troca.emit.bind(Nome.ACADEMIA))
	else:
		_mostrar_botao("BATALHA_TENTAR_DE_NOVO", pedir_luta)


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


## A lição 1 explica a luta em três avisos.
func _guiada() -> bool:
	return _leitor.licao() == 1


func _ao_ficar_exposta(do_rival: bool) -> void:
	if do_rival and _guiada():
		# Fica até o fim: é o segundo aviso, e o terceiro é a vitória.
		_avisar(tr("GUIA_EXPOSTA"))
		return
	_avisar(tr("BATALHA_RIVAL_EXPOSTA" if do_rival else "BATALHA_VOCE_EXPOSTA"))
	_relogio_do_aviso = create_tween()
	_relogio_do_aviso.tween_interval(SEGUNDOS_DO_AVISO)
	_relogio_do_aviso.tween_callback(_avisar.bind(""))


func _ao_terminar() -> void:
	_controles.hide()
	# Os três sons têm o nome do resultado.
	Sons.tocar(_leitor.resultado())
	var venceu: bool = _leitor.resultado() == &"vitoria"
	_avisar(tr("GUIA_VITORIA" if venceu and _guiada() else "RESULTADO_" + String(_leitor.resultado()).to_upper()))
	_mostrar_botao("BATALHA_VER_RESULTADO", _ver_resultado)
	luta_terminou.emit()


func _ver_resultado() -> void:
	_servidor.guardar_luta_vista(_leitor)
	pediu_troca.emit(Nome.RESULTADO)


## Fica até o próximo aviso. O que some sozinho ganha um relógio depois.
func _avisar(texto: String) -> void:
	if _relogio_do_aviso != null:
		_relogio_do_aviso.kill()
	_aviso.text = texto
	# Vazio, ele devolve o espaço à luta.
	_aviso.visible = not texto.is_empty()


func _mostrar_botao(texto: String, acao: Callable) -> void:
	_acao = acao
	_lutar.text = tr(texto)
	_lutar.show()
	_lutar.grab_focus()
