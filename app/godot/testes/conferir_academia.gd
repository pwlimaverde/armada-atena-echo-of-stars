extends "res://testes/conferencia.gd"
## A abertura e a Academia pela tela, contra o servidor do jogo. Um modo por vez:
## --abertura=<apelido>, sem conta: a história, o nome e a luta guiada, com os três avisos;
## --fechada, em conta sem a lição 1: da recusa da Arena à Academia, e de volta à Arena aberta;
## sem opção, em conta que já venceu a lição 1: erra e acerta as lições 2 a 6.
## A abertura é medida no relógio de verdade: rode sem --fixed-fps, que conta a espera da rede em
## quadros e não em segundos.
## godot --headless --path app/godot res://testes/conferir_academia.tscn
## Escreve "LICAO <número> <resposta> <resultado>" a cada luta.

## Para ler a história, de 55 palavras, e escrever o nome.
const SEGUNDOS_DE_LEITURA: float = 30.0
const LICOES: int = 6
## O servidor aceita uma luta por segundo e 60 pedidos por minuto, e aqui ninguém para para ler.
const MILISSEGUNDOS_ENTRE_LUTAS: int = 1200
const CONTEUDO: String = "Margem/Coluna/Rolagem/Conteudo/"

var _nome_novo: String = ""
var _batalha: TelaDaBatalha

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	for argumento: String in OS.get_cmdline_user_args():
		if argumento.begins_with("--abertura="):
			_nome_novo = argumento.trim_prefix("--abertura=")
			return [_ler_a_historia, _nome_recusado, _assumir_o_comando, _ver_os_tres_avisos, _resultado_da_primeira]
		if argumento == "--fechada":
			return [_arena_fechada, _academia_nova, _arena_aberta]
	return [_trocar_os_ajustes, _abrir_a_academia, _errar_e_acertar, _repetir_sem_premio]


func _ler_a_historia() -> void:
	var tela: Tela = _principal.tela()
	_exigir(tela is TelaDeInicio, "o jogo não abriu na primeira tela")
	for frase: int in [1, 2, 3]:
		var rotulo: Label = tela.get_node("Margem/Coluna/Historia/Frase%d" % frase)
		_exigir(rotulo.is_visible_in_tree() and tr(rotulo.text) != rotulo.text, "falta a frase %d da história" % frase)
	_exigir(not _passo().is_visible_in_tree() and not _principal.aba(Tela.Nome.TREINO).is_visible_in_tree(), "sem conta, a primeira tela já deixa lutar")
	await _capturar("abertura_1_historia")
	if _capturas.is_empty():
		await get_tree().create_timer(SEGUNDOS_DE_LEITURA).timeout


## O servidor recusa, a tela mostra a frase dele, e dá para corrigir.
func _nome_recusado() -> void:
	var inicio: TelaDeInicio = _principal.tela()
	var criar: Button = inicio.get_node("Margem/Coluna/Conta/Botoes/Criar")
	_escrever("!")
	_exigir(criar.disabled, "dá para pedir duas contas ao mesmo tempo")
	await _esperar(func() -> bool: return not criar.disabled, "a recusa do nome")
	if _falhou:
		return
	print("RECUSA %s" % inicio.aviso())
	_exigir(not _servidor.tem_conta() and inicio.aviso().begins_with("Use de 3 a 16"), "o nome recusado mostra: %s" % inicio.aviso())


## Do nome direto para a luta: nenhum outro toque.
func _assumir_o_comando() -> void:
	var lutar: Button = _passo()
	_servidor.conta_criada.connect(func() -> void:
		_exigir(not lutar.is_visible_in_tree(), "dá para treinar antes da lição 1")
		# Se `VerEu` falhar logo depois de criar a conta, o botão já é o da lição 1.
		_servidor.jogador_falhou.emit("sem_conexao", "")
		_exigir(lutar.is_visible_in_tree() and lutar.text == tr("INICIO_PRIMEIRA_LUTA"), "conta criada e sem rede, o botão é: %s" % lutar.text))
	_escrever(_nome_novo)
	await _lutando()


## O primeiro enquanto há nave rival, o segundo da queda da última ao fim, e o terceiro no fim.
func _ver_os_tres_avisos() -> void:
	_exigir(_batalha.leitor().licao() == 1, "a primeira luta não é a da lição 1")
	var vistos: Array[String] = []
	while not _falhou and not _grande().is_visible_in_tree():
		var esperado: String = tr("GUIA_NAVES" if _naves_rivais() > 0 else "GUIA_EXPOSTA")
		_exigir(_batalha.aviso() == esperado, "aos %.1f s, com %d naves rivais, o aviso é: %s" % [_batalha.campo().segundos(), _naves_rivais(), _batalha.aviso()])
		if esperado not in vistos:
			vistos.append(esperado)
			print("AVISO aos %.1f s: %s" % [_batalha.campo().segundos(), esperado])
			await _capturar("abertura_%d_aviso" % (vistos.size() + 1))
		await get_tree().process_frame
	if _falhou:
		return
	print("AVISO aos %.1f s: %s" % [_batalha.campo().segundos(), _batalha.aviso()])
	_exigir(vistos.size() == 2 and _batalha.aviso() == tr("GUIA_VITORIA"), "a luta guiada acabou com: %s" % _batalha.aviso())
	await _capturar("abertura_4_aviso")
	# Desde que o jogo abriu, com a carga e a rede.
	var segundos: float = Time.get_ticks_msec() / 1000.0
	print("ABERTURA %.1f s, de abrir o jogo ao fim da lição 1" % segundos)
	if _capturas.is_empty():
		_exigir(segundos > SEGUNDOS_DE_LEITURA and segundos < 60.0, "a abertura levou %.1f s" % segundos)


func _resultado_da_primeira() -> void:
	await _ver_o_resultado(1, 1, true)
	if _falhou:
		return
	_exigir(_texto("Restam") == tr("LICAO_ABRIU"), "depois da lição 1: %s" % _texto("Restam"))
	await _capturar("abertura_5_resultado")
	_principal.voltar()
	await _no_inicio()
	_exigir(_passo().text == tr("PASSO_IR_LICAO") and _servidor.numero_do_passo() == 2, "depois da vitória, o botão é: %s" % _passo().text)


func _arena_fechada() -> void:
	await _no_inicio()
	_exigir(_passo().text == tr("INICIO_PRIMEIRA_LUTA"), "sem a lição 1, o botão é: %s" % _passo().text)
	if _falhou:
		return
	_apertar((_principal.tela() as TelaDeInicio).base().get_node("Conteudo/Blocos/Progresso/Arena") as Button)
	await _desafiar()
	await _esperar(func() -> bool: return _grande().is_visible_in_tree(), "a recusa da Arena")
	if _falhou:
		return
	print("RECUSA %s" % _batalha.aviso())
	_exigir("primeira lição" in _batalha.aviso() and _grande().text == tr("ACADEMIA_IR"), "a Arena fechada mostra: %s" % _batalha.aviso())
	if _falhou:
		return
	_apertar(_grande())
	await _na_academia(0)


func _academia_nova() -> void:
	var academia: TelaDaAcademia = _principal.tela()
	for licao: int in range(2, LICOES + 1):
		var botao: Button = academia.botao(licao)
		_exigir(botao.disabled and botao.text.ends_with("depois da lição %d" % (licao - 1)), "a lição fechada mostra: %s" % botao.text)
	_apertar(academia.botao(1))
	await _na_licao(1)
	await _responder(1, 1, true)
	await _perder_a_primeira()
	_principal.voltar()
	await _na_academia(1)
	_principal.voltar()


## No servidor, a lição 1 sempre vence. A derrota é simulada só na tela de resultado: o botão
## precisa levar à mesma luta, sem outra escolha.
func _perder_a_primeira() -> void:
	if _falhou:
		return
	_principal.tela().call("_mostrar_licao", 1, false)
	_exigir(_texto("Titulo") == tr("LICAO_ERRADA") and _proximo().text == tr("BATALHA_TENTAR_DE_NOVO"), "a derrota na lição 1 oferece: %s" % _proximo().text)
	if _falhou:
		return
	OS.delay_msec(MILISSEGUNDOS_ENTRE_LUTAS)
	_apertar(_proximo())
	await _lutando()
	if _falhou:
		return
	_apertar(_batalha.get_node("Margem/Coluna/Botoes/Controles/Pular"))
	await _esperar(func() -> bool: return _grande().is_visible_in_tree(), "o fim da luta repetida")
	await _ver_o_resultado(1, 1, true, true)


func _arena_aberta() -> void:
	await _desafiar()
	await _esperar(func() -> bool: return not _batalha.apresentacao().is_empty(), "o rival da Arena aberta")


## Cada botão muda o texto, o jogo e o arquivo do aparelho. No fim, tudo volta ao padrão.
func _trocar_os_ajustes() -> void:
	await _no_inicio()
	_apertar(_principal.aba(Tela.Nome.PERFIL))
	for ligado: bool in [false, true]:
		if _falhou:
			return
		_apertar(_do_perfil("Som"))
		_apertar(_do_perfil("Claroes"))
		var guardado: ConfigFile = ConfigFile.new()
		_exigir(guardado.load(Ajustes.ARQUIVO) == OK, "os ajustes não foram guardados")
		_exigir(_do_perfil("Som").text == ("AJUSTE_SOM_LIGADO" if ligado else "AJUSTE_SOM_DESLIGADO"), "o botão de som mostra: %s" % _do_perfil("Som").text)
		_exigir(AudioServer.is_bus_mute(0) != ligado and guardado.get_value("jogo", "com_som") == ligado, "o som não seguiu o botão")
		_exigir(Ajustes.reduzir_claroes != ligado and guardado.get_value("jogo", "reduzir_claroes") != ligado, "os clarões não seguiram o botão")


func _abrir_a_academia() -> void:
	_principal.voltar()
	await _no_inicio()
	if _falhou:
		return
	_apertar(_principal.aba(Tela.Nome.TREINO))
	_apertar(_principal.tela().get_node(CONTEUDO + "Academia") as Button)
	await _na_academia(1)
	await _capturar("academia_1_licoes")


## Cada lição com as duas respostas erradas e, depois, a certa, que abre a seguinte.
func _errar_e_acertar() -> void:
	if _falhou:
		return
	_apertar((_principal.tela() as TelaDaAcademia).botao(2))
	for licao: int in range(2, LICOES + 1):
		await _na_licao(licao)
		if licao == 2:
			await _capturar("academia_2_licao")
		var ordem: PackedInt32Array = _servidor.academia().opcoes()
		for opcao: int in [2, 3, 1]:
			await _responder(licao, opcao, opcao == 1)
			if _falhou:
				return
			if licao == 2 and opcao != 3:
				await _capturar("academia_%s" % ("4_certa" if opcao == 1 else "3_errada"))
			if opcao != 1:
				_exigir(_proximo().text == tr("LICAO_OUTRA_RESPOSTA"), "depois do erro, o botão é: %s" % _proximo().text)
				_apertar(_proximo())
				await _na_licao(licao)
				_exigir(_servidor.academia().opcoes() == ordem, "as respostas mudaram de lugar")
		if licao < LICOES:
			_exigir(_proximo().text == tr("LICAO_PROXIMA"), "depois do acerto, o botão é: %s" % _proximo().text)
			_apertar(_proximo())
	_exigir(not _proximo().visible and _texto("Restam") == tr("LICAO_TODAS"), "a última lição mostra: %s" % _texto("Restam"))


func _repetir_sem_premio() -> void:
	_principal.voltar()
	await _na_academia(LICOES)
	if _falhou:
		return
	_apertar((_principal.tela() as TelaDaAcademia).botao(2))
	await _na_licao(2)
	_exigir(_texto("Premio") == tr("LICAO_FEITA"), "a lição concluída mostra: %s" % _texto("Premio"))
	await _responder(2, 1, true, true)


func _responder(licao: int, opcao: int, certa: bool, ja_feita: bool = false) -> void:
	if _falhou:
		return
	OS.delay_msec(MILISSEGUNDOS_ENTRE_LUTAS)
	_apertar((_principal.tela() as TelaDaLicao).resposta(opcao))
	await _lutando()
	if _falhou:
		return
	_apertar(_batalha.get_node("Margem/Coluna/Botoes/Controles/Pular"))
	await _esperar(func() -> bool: return _grande().is_visible_in_tree(), "o fim da luta")
	await _ver_o_resultado(licao, opcao, certa, ja_feita)


func _ver_o_resultado(licao: int, opcao: int, certa: bool, ja_feita: bool = false) -> void:
	if _falhou:
		return
	_apertar(_grande())
	await _esperar(func() -> bool: return _principal.tela() is TelaDeResultado, "o resultado")
	await _esperar(func() -> bool: return _texto("Restam") != tr("ACADEMIA_CARREGANDO"), "a próxima lição")
	if _falhou:
		return
	var leitor: LeitorDaLuta = _servidor.luta_vista()
	print("LICAO %d %d %s" % [licao, opcao, leitor.resultado()])
	_exigir(leitor.licao() == licao, "a luta é da lição %d, e não da %d" % [leitor.licao(), licao])
	_exigir((leitor.resultado() == &"vitoria") == certa, "a resposta %d da lição %d deu %s" % [opcao, licao, leitor.resultado()])
	_exigir(_texto("Titulo") == tr("LICAO_CERTA" if certa else "LICAO_ERRADA"), "o título é: %s" % _texto("Titulo"))
	_exigir((_texto("Premio") != tr("RESULTADO_SEM_PREMIO")) == (certa and not ja_feita), "o prêmio é: %s" % _texto("Premio"))
	var frase: String = _servidor.academia().explicacao(licao) if certa else tr("LICAO_ERROU")
	_exigir(not frase.is_empty() and _texto("Frase") == frase, "a explicação é: %s" % _texto("Frase"))
	_exigir(not _principal.tela().get_node("Margem/Coluna/Botoes/Ajustar").visible, "a lição oferece ajustar a frota")


func _desafiar() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDeDesafio, "a tela de desafio")
	if _falhou:
		return
	var desafiar: Button = _principal.tela().get_node("Margem/Coluna/Botoes/Desafiar")
	await _esperar(func() -> bool: return not desafiar.disabled, "as lutas de hoje")
	if _falhou:
		return
	_apertar(desafiar)
	await _na_batalha()


func _na_batalha() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaBatalha, "a batalha")
	if not _falhou:
		_batalha = _principal.tela()


## Na lição, a luta começa sem apresentar o rival.
func _lutando() -> void:
	await _na_batalha()
	await _esperar(func() -> bool: return _batalha.leitor() != null, "a luta da lição")


## Com o próximo passo na tela, o servidor já disse se falta a lição 1.
func _no_inicio() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a primeira tela")
	await _esperar(func() -> bool: return (_principal.tela() as TelaDeInicio).base().passo().is_visible_in_tree(), "o próximo passo")


func _na_academia(feitas: int) -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaAcademia, "a Academia")
	var texto: String = tr("ACADEMIA_FEITAS") % [feitas, LICOES]
	await _esperar(func() -> bool: return (_principal.tela() as TelaDaAcademia).aviso() == texto, texto)


func _na_licao(licao: int) -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaLicao, "a lição %d" % licao)
	if _falhou:
		return
	_exigir(_texto("Numero") == tr("LICAO_NUMERO") % [licao, LICOES], "a lição aberta é: %s" % _texto("Numero"))
	var opcoes: PackedInt32Array = _servidor.academia().opcoes()
	_exigir((_principal.tela() as TelaDaLicao).resposta(opcoes[0]).has_focus(), "a lição abriu sem foco")
	for quadro: int in 4:
		await get_tree().process_frame
	var rolagem: ScrollContainer = _principal.tela().get_node("Margem/Coluna/Rolagem")
	_exigir(rolagem.scroll_vertical == 0, "a lição abriu sem mostrar a pergunta")
	_exigir(not _texto("Situacao").is_empty() and "Módulos: " in _texto("Rival"), "a lição mostra o rival: %s" % _texto("Rival"))


func _naves_rivais() -> int:
	var leitor: LeitorDaLuta = _batalha.leitor()
	var pecas: Array[Peca] = _batalha.campo().pecas()
	var vivas: int = 0
	for numero: int in pecas.size():
		if leitor.e_do_rival(numero) and not leitor.e_nave_mae(numero) and pecas[numero].em_campo():
			vivas += 1
	return vivas


func _escrever(apelido: String) -> void:
	var campo: LineEdit = _principal.tela().get_node("Margem/Coluna/Conta/Apelido")
	campo.text = apelido
	campo.text_submitted.emit(apelido)


func _do_perfil(nome: String) -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/" + nome)


func _passo() -> Button:
	return (_principal.tela() as TelaDeInicio).base().passo()


func _texto(nome: String) -> String:
	return (_principal.tela().get_node(CONTEUDO + nome) as Label).text


## O botão grande da batalha: ver o resultado ou ir para a Academia.
func _grande() -> Button:
	return _batalha.get_node("Margem/Coluna/Botoes/Lutar")


func _proximo() -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/Proximo")
