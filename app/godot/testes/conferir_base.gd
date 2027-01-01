extends "res://testes/conferencia.gd"
## A Base pela tela, contra o servidor do jogo: um só próximo passo, um toque até ele e as abas.
## --passo=<destino>[:<número>] é o que a conta precisa mostrar: licao:2, missao:1, arena, treino.
## A ordem inteira está nos testes de `cliente_nucleo::Passo`.
## godot --headless --path app/godot res://testes/conferir_base.tscn -- --passo=missao:1
## Opção: --capturas=<pasta>, que exige janela.

const DESTINOS: Dictionary[String, Tela.Nome] = {
	"licao": Tela.Nome.LICAO,
	"missao": Tela.Nome.MISSAO,
	"arena": Tela.Nome.DESAFIO,
	"treino": Tela.Nome.TREINO,
}

var _destino: String = ""
var _numero: int = 0

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--passo="):
			var partes: PackedStringArray = argumento.trim_prefix("--passo=").split(":")
			_destino = partes[0]
			_numero = int(partes[1]) if partes.size() > 1 else 0
	return [_um_so_passo, _sem_foco, _abas, _sair_no_meio_de_salvar, _um_toque]


func _um_so_passo() -> void:
	await _na_base()
	if _falhou:
		return
	print("PASSO %s %d: %s" % [_servidor.destino_do_passo(), _servidor.numero_do_passo(), _base().frase()])
	_exigir(_servidor.destino_do_passo() == _destino and _servidor.numero_do_passo() == _numero, "o próximo passo é: %s" % _base().frase())
	_exigir(not _base().frase().is_empty() and "{" not in _base().frase(), "a frase do passo é: %s" % _base().frase())
	_exigir(_base().passo().has_focus(), "a Base abriu sem foco no próximo passo")
	_exigir(_base().vitrine().quantas() == _servidor.pecas_da_frota().size(), "a frota em 3D não é a que está em uso")
	_exigir(_principal.topo().comandante().begins_with("Comandante ") and not _servidor.nivel().is_empty(), "o topo mostra: %s" % _principal.topo().comandante())
	await _capturar("base_1_%s" % _destino)
	(_base().get_node("Conteudo/Blocos/Progresso/Arena") as Button).grab_focus()
	await _capturar("base_2_fim_da_tela")


## Sem foco nenhum, a tecla de confirmar dá o passo assim mesmo.
func _sem_foco() -> void:
	get_viewport().gui_release_focus()
	var evento: InputEventAction = InputEventAction.new()
	evento.action = &"ui_accept"
	evento.pressed = true
	get_viewport().push_input(evento)
	_no_destino()
	_apertar(_principal.aba(Tela.Nome.INICIO))
	await _na_base()


## Cada aba abre a tela dela, e voltar leva à Base.
func _abas() -> void:
	for nome: Tela.Nome in [Tela.Nome.FROTA, Tela.Nome.CAMPANHA, Tela.Nome.TREINO, Tela.Nome.PERFIL]:
		if nome == Tela.Nome.CAMPANHA and _numero == 18:
			# Abrir a campanha copiaria a frota para o Eco.
			continue
		_apertar(_principal.aba(nome))
		_exigir(_principal.tela().scene_file_path == Principal.CENAS[nome].resource_path, "a aba %d abriu outra tela" % nome)
		_exigir(_principal.aba(nome).text.begins_with("• ") and _principal.aba(nome).is_visible_in_tree(), "a aba aberta não está marcada")
		if nome == Tela.Nome.PERFIL:
			await _capturar("base_3_perfil")
	_principal.voltar()
	await _na_base()


## Quem sai da Frota no meio de salvar volta e acha o botão certo. O aviso é o da frota salva,
## mesmo com outra aberta, e a peça liberada com a tela aberta ganha botão.
func _sair_no_meio_de_salvar() -> void:
	_apertar(_principal.aba(Tela.Nome.FROTA))
	var frota: TelaDaFrota = _principal.tela()
	var modulo: String = _modulo_em_uso(frota)
	if _falhou:
		return
	_apertar(_do_modulo(frota, "Tirar_" + modulo))
	_apertar(_salvar(frota))
	_exigir(_salvar(frota).disabled, "dá para salvar duas vezes")
	_apertar(_principal.aba(Tela.Nome.PERFIL))
	_apertar(_principal.aba(Tela.Nome.FROTA))
	frota = _principal.tela()
	await _esperar(func() -> bool: return not _servidor.guardando(), "a frota salva")
	_exigir(_salvar(frota).disabled and _salvar(frota).text == tr("FROTA_SALVA"), "de volta, o botão de salvar mostra: %s" % _salvar(frota).text)
	_apertar(_do_modulo(frota, "Acoplar_" + modulo))
	var salva: int = _servidor.oficina().vaga()
	_apertar(_salvar(frota))
	_apertar(frota.vaga(salva % 3 + 1))
	await _esperar(func() -> bool: return not _servidor.guardando(), "a frota salva de novo")
	_exigir(frota.aviso() == tr("FROTA_GUARDADA") % salva, "com outra frota aberta, o aviso é: %s" % frota.aviso())
	_perder_os_botoes(frota)
	_apertar(_principal.aba(Tela.Nome.INICIO))
	await _na_base()


## Tirar e devolver um módulo deixa a frota completa e, no fim, com as mesmas peças.
func _modulo_em_uso(frota: TelaDaFrota) -> String:
	for modulo: String in _servidor.oficina().modulos_liberados():
		if not _do_modulo(frota, "Tirar_" + modulo).disabled:
			return modulo
	_falhar("a frota não tem módulo")
	return ""


func _do_modulo(frota: TelaDaFrota, nome: String) -> Button:
	return frota.get_node("Margem/Coluna/Rolagem/Conteudo/Modulos").find_child(nome, true, false)


## Como se a nave tivesse sido liberada com a tela aberta: some o botão, e a
## próxima resposta do servidor o traz de volta ao lugar dele.
func _perder_os_botoes(frota: TelaDaFrota) -> void:
	if _falhou:
		return
	var nave: String = _servidor.oficina().naves_liberadas()[0]
	var lista: Node = frota.nave(nave).get_parent()
	for botoes: String in ["_naves", "_defletores"]:
		var guardados: Dictionary = frota.get(botoes)
		(guardados[nave] as Button).free()
		guardados.erase(nave)
	_servidor.jogador_recebido.emit("Teste")
	_exigir(frota.nave(nave) == lista.get_child(0) and not frota.nave(nave).text.is_empty(), "a nave liberada com a tela aberta ficou sem botão")


func _um_toque() -> void:
	if _falhou:
		return
	_apertar(_base().passo())
	_no_destino()
	if _falhou:
		return
	if _destino == "missao":
		_exigir(_servidor.campanha().escolhida() == _numero, "o passo abriu a missão %d" % _servidor.campanha().escolhida())
		_principal.voltar()
		_exigir(_principal.tela() is TelaDaCampanha, "voltar da missão não leva à campanha")
	elif _destino == "licao":
		_exigir(_servidor.academia().escolhida() == _numero, "o passo abriu a lição %d" % _servidor.academia().escolhida())
		_principal.voltar()
		_exigir(_principal.tela() is TelaDaAcademia, "voltar da lição não leva à Academia")


func _no_destino() -> void:
	if not _falhou:
		var esperada: String = Principal.CENAS[DESTINOS[_destino]].resource_path
		_exigir(_principal.tela().scene_file_path == esperada, "um toque levou a %s" % _principal.tela().scene_file_path)


func _na_base() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a Base")
	await _esperar(func() -> bool: return _base().passo().is_visible_in_tree() and _servidor.lutas_restantes() >= 0, "o próximo passo")


func _base() -> PainelDaBase:
	return (_principal.tela() as TelaDeInicio).base()


func _salvar(frota: TelaDaFrota) -> Button:
	return frota.get_node("Margem/Coluna/Barra/Salvar")
