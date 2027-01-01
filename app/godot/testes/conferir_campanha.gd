extends "res://testes/conferencia.gd"
## A campanha pela tela, contra o servidor do jogo. `testes/campanha_de_teste.sql` prepara a conta.
## Um modo por vez:
## sem opção, conta do nível 1: missões na ordem e no nível, prêmio uma vez e a melhor marca;
## --sem-ouro, com a missão 18 aberta e nenhuma frota do Ouro em uso: ainda não há o que copiar;
## --eco, com a frota 2 do Ouro em uso: a Academia não copia, a campanha copia a 1, e ela não muda.
## godot --headless --path app/godot res://testes/conferir_campanha.tscn
## Opção: --capturas=<pasta>, que exige janela.
## Escreve "MISSAO <número> <resultado> <estrelas>" a cada luta.

const MISSOES: int = 18
## O servidor aceita uma luta por segundo.
const MILISSEGUNDOS_ENTRE_LUTAS: int = 1200
const CONTEUDO: String = "Margem/Coluna/Rolagem/Conteudo/"

## A frota do Eco, como a tela a mostrou na chegada.
var _copia: PackedStringArray = []

@onready var _servidor: ClienteDoJogo = Servidor


func _etapas() -> Array[Callable]:
	var opcoes: PackedStringArray = OS.get_cmdline_user_args()
	if "--sem-ouro" in opcoes:
		return [_abrir_a_campanha, _sem_o_que_copiar]
	if "--eco" in opcoes:
		return [_passar_pela_academia, _trocar_a_frota_antes, _abrir_a_campanha, _chegar_ao_eco, _vencer_o_eco, _o_eco_nao_mudou, _voltar_aos_capitulos]
	return [_abrir_a_campanha, _campanha_nova, _perder_a_primeira, _vencer_a_primeira, _melhorar_a_marca, _nao_piorar_a_marca, _acender_o_farol]


func _abrir_a_campanha() -> void:
	await _na_aba(Tela.Nome.CAMPANHA)
	await _na_campanha()


func _campanha_nova() -> void:
	_resumo(0, 0)
	_diz(1, "1. Sinal perdido: lutar")
	_diz(2, "2. O primeiro guardião: abre depois da missão 1")
	_diz(3, "3. Chuva de cinzas: abre no nível 2, depois da missão 2")
	_exigir(_campanha().farol(1).text == "Farol 1, Partida: apagado", "o Farol 1 mostra: %s" % _campanha().farol(1).text)
	for missao: int in range(1, MISSOES + 1):
		_exigir(_campanha().botao(missao).disabled == (missao > 1), "missão %d aberta ou fechada fora da ordem" % missao)
	_exigir(_campanha().botao(1).has_focus(), "a campanha abriu sem foco na missão da vez")
	await _capturar("campanha_1_lista")


func _perder_a_primeira() -> void:
	await _abrir(1)
	if _falhou:
		return
	_exigir(_texto("Numero") == tr("MISSAO_NUMERO") % [1, MISSOES], "a missão aberta é: %s" % _texto("Numero"))
	_exigir("Farol da Partida" in _texto("Historia") and "Interceptadores" in _texto("Dica"), "faltam a história e a dica")
	_exigir(_texto("Rival").count("Interceptador") == 2, "a frota inimiga é: %s" % _texto("Rival"))
	_exigir("Bronze" in _texto("Frota"), "a frota do jogador é: %s" % _texto("Frota"))
	_exigir(_texto("Premio") == tr("LICAO_PREMIO") % "+10 de experiência e +20 moedas", "o prêmio da missão é: %s" % _texto("Premio"))
	await _capturar("campanha_2_missao")
	await _lutar(1, 0, "")
	if _falhou:
		return
	_exigir(_proximo().text == tr("BATALHA_TENTAR_DE_NOVO"), "depois da derrota, o botão é: %s" % _proximo().text)
	_apertar(_principal.tela().get_node("Margem/Coluna/Botoes/Voltar"))
	await _na_campanha()
	_resumo(0, 0)
	_diz(2, "2. O primeiro guardião: abre depois da missão 1")


func _vencer_a_primeira() -> void:
	await _abrir(1)
	await _usar_a_frota(1, 0)
	await _lutar(1, 1, "+10 de experiência e +20 moedas")
	await _voltar_a_campanha()
	_resumo(0, 1)
	_diz(1, "1. Sinal perdido: 1 de 3 estrelas")
	_diz(2, "2. O primeiro guardião: lutar")
	if not _falhou:
		_exigir(_campanha().botao(2).has_focus(), "a missão que abriu não tem o foco")


func _melhorar_a_marca() -> void:
	await _abrir(1)
	await _usar_a_frota(2, 0)
	await _lutar(1, 3, "")
	await _capturar("campanha_3_resultado")
	await _voltar_a_campanha()
	_resumo(0, 3)


func _nao_piorar_a_marca() -> void:
	await _abrir(1)
	if not _falhou:
		_exigir(_texto("Premio") == tr("MISSAO_VENCIDA") % 3, "a missão vencida mostra: %s" % _texto("Premio"))
	await _usar_a_frota(1, 0)
	await _lutar(1, 1, "")
	await _voltar_a_campanha()
	_resumo(0, 3)
	_diz(1, "1. Sinal perdido: 3 de 3 estrelas")


## A missão 3 já tem a anterior vencida, e só falta o nível.
func _acender_o_farol() -> void:
	await _abrir(2)
	await _usar_a_frota(2, 0)
	await _lutar(2, 2, "+10 de experiência e +20 moedas")
	if not _falhou:
		_exigir(_texto("Restam").ends_with("Você acendeu o Farol 1, Partida."), "o resultado do guardião mostra: %s" % _texto("Restam"))
	await _capturar("campanha_4_farol")
	await _voltar_a_campanha()
	_resumo(1, 5)
	_diz(3, "3. Chuva de cinzas: abre no nível 2")
	if _falhou:
		return
	_exigir(_campanha().botao(3).disabled, "a missão 3 abriu sem o nível")
	_exigir(_campanha().farol(1).text == "Farol 1, Partida: aceso", "o Farol 1 mostra: %s" % _campanha().farol(1).text)


func _sem_o_que_copiar() -> void:
	await _abrir(18)
	if _falhou:
		return
	var tela: TelaDaMissao = _principal.tela()
	var chegou: Array[bool] = [false]
	_servidor.campanha_recebida.connect(func() -> void: chegou[0] = true, CONNECT_ONE_SHOT)
	await _esperar(func() -> bool: return chegou[0], "a missão 18 outra vez")
	_exigir(tela.aviso() == tr("MISSAO_ESPERA_A_COPIA") and _da_missao("Lutar").disabled, "sem frota do Ouro, a missão 18 mostra: %s" % tela.aviso())
	await _capturar("campanha_5_sem_copia")


## Com a missão 18 já aberta: se as lições copiassem a frota em uso, a 2, o Eco seria ela.
func _passar_pela_academia() -> void:
	await _na_aba(Tela.Nome.TREINO)
	if not _falhou:
		_apertar(_principal.tela().get_node(CONTEUDO + "Academia"))
	await _esperar(func() -> bool: return _principal.tela() is TelaDaAcademia and (_principal.tela() as TelaDaAcademia).botao(1) != null, "as lições")
	_principal.voltar()


func _trocar_a_frota_antes() -> void:
	await _na_aba(Tela.Nome.FROTA)
	await _na_frota(1, 2)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio, "a primeira tela")


## Contra a própria cópia, a mesma frota perde.
func _chegar_ao_eco() -> void:
	_resumo(8, 17)
	await _abrir(18)
	if _falhou:
		return
	_copia = _servidor.campanha().frota_do_rival()
	print("ECO %s" % " | ".join(_copia))
	_exigir(" em C2M" in _texto("Rival") and " em S1M" not in _texto("Rival"), "o Eco não copiou a frota da chegada: %s" % _texto("Rival"))
	await _capturar("campanha_6_eco")
	await _lutar(18, 0, "")


## Do resultado à montagem, já no Ouro, e de volta à mesma missão.
func _vencer_o_eco() -> void:
	if _falhou:
		return
	_apertar(_principal.tela().get_node("Margem/Coluna/Botoes/Ajustar"))
	await _na_frota(2, 2)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeResultado, "a volta ao resultado")
	if _falhou:
		return
	OS.delay_msec(MILISSEGUNDOS_ENTRE_LUTAS)
	_apertar(_proximo())
	await _assistir(18, 3, "+30 de experiência e +50 moedas")
	if _falhou:
		return
	_exigir(_servidor.luta_vista().frota_do_rival() == _copia, "a frota do Eco mudou na luta: %s" % _texto("Frota"))
	_exigir(_texto("Restam").ends_with("Você acendeu o Farol 9, Origem."), "o resultado do Eco mostra: %s" % _texto("Restam"))


func _o_eco_nao_mudou() -> void:
	await _voltar_a_campanha()
	_resumo(9, 20)
	await _abrir(18)
	if _falhou:
		return
	_exigir(_servidor.campanha().frota_do_rival() == _copia, "a frota do Eco mudou na tela: %s" % _texto("Rival"))
	_principal.voltar()
	await _na_campanha()


## Do nível 9 às missões do Bronze e da Prata, cada uma com a frota do seu rank.
func _voltar_aos_capitulos() -> void:
	for caso: Array in [[1, 0, "sa sc"], [7, 1, "na fc fi"]]:
		await _abrir(caso[0])
		if _falhou:
			return
		_apertar(_da_missao("Preparar"))
		await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a frota do rank")
		if _falhou:
			return
		_exigir(_servidor.oficina().rank() == caso[1], "a missão %d abriu a frota do rank %d" % [caso[0], _servidor.oficina().rank()])
		_principal.voltar()
		await _esperar(func() -> bool: return _principal.tela() is TelaDaMissao, "a volta à missão")
		await _lutar(caso[0], 3, "")
		if _falhou:
			return
		var naves: String = " ".join(_naves_do_jogador())
		_exigir(naves == caso[2], "a missão %d usou %s" % [caso[0], naves])
		await _voltar_a_campanha()
	_resumo(9, 24)


func _naves_do_jogador() -> PackedStringArray:
	var leitor: LeitorDaLuta = _servidor.luta_vista()
	var naves: PackedStringArray = []
	for peca: int in leitor.quantidade_de_pecas():
		if not leitor.e_do_rival(peca) and not leitor.e_nave_mae(peca):
			naves.append(leitor.codigo_da_peca(peca))
	return naves


## Passa pela Base, que não pode copiar a frota para o Eco, e espera o próximo passo dela.
func _na_aba(aba: Tela.Nome) -> void:
	_principal.abrir_aba(Tela.Nome.INICIO)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeInicio and (_principal.tela() as TelaDeInicio).base().passo().is_visible_in_tree(), "o próximo passo")
	if not _falhou:
		_apertar(_principal.aba(aba))


func _campanha() -> TelaDaCampanha:
	return _principal.tela()


func _na_campanha() -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaCampanha and _campanha().botao(1) != null, "as missões")


func _voltar_a_campanha() -> void:
	if _falhou:
		return
	_exigir(_proximo().text == tr("RESULTADO_CAMPANHA"), "depois da vitória, o botão é: %s" % _proximo().text)
	_apertar(_proximo())
	await _na_campanha()


func _resumo(acesos: int, estrelas: int) -> void:
	if _falhou:
		return
	var esperado: String = "Faróis acesos: %d de 9. Estrelas: %d de 54." % [acesos, estrelas]
	_exigir(_campanha().aviso() == esperado, "a campanha mostra: %s" % _campanha().aviso())


func _diz(missao: int, texto: String) -> void:
	if not _falhou:
		_exigir(_campanha().botao(missao).text == texto, "a missão %d mostra: %s" % [missao, _campanha().botao(missao).text])


func _abrir(missao: int) -> void:
	if _falhou:
		return
	_apertar(_campanha().botao(missao))
	await _esperar(func() -> bool: return _principal.tela() is TelaDaMissao, "a missão %d" % missao)


func _da_missao(nome: String) -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/" + nome)


func _usar_a_frota(numero: int, rank: int) -> void:
	if _falhou:
		return
	_apertar(_da_missao("Preparar"))
	await _na_frota(numero, rank)
	await _esperar(func() -> bool: return _principal.tela() is TelaDaMissao, "a volta à missão")


## Põe em uso a frota deste número, no rank que a montagem abriu, e volta.
func _na_frota(numero: int, rank: int) -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaFrota, "a montagem")
	if _falhou:
		return
	var tela: TelaDaFrota = _principal.tela()
	_exigir(_servidor.oficina().rank() == rank, "a montagem abriu no rank %d" % _servidor.oficina().rank())
	_apertar(tela.vaga(numero))
	_apertar(tela.get_node("Margem/Coluna/Barra/Usar"))
	await _esperar(func() -> bool: return tela.aviso() == tr("FROTA_ATIVADA") % numero, "a frota %d em uso" % numero)
	_principal.voltar()


## Zero estrela é derrota. Prêmio vazio é luta sem prêmio.
func _lutar(missao: int, estrelas: int, premio: String) -> void:
	if _falhou:
		return
	OS.delay_msec(MILISSEGUNDOS_ENTRE_LUTAS)
	_apertar(_da_missao("Lutar"))
	await _assistir(missao, estrelas, premio)


func _assistir(missao: int, estrelas: int, premio: String) -> void:
	await _esperar(func() -> bool: return _principal.tela() is TelaDaBatalha and (_principal.tela() as TelaDaBatalha).leitor() != null, "a luta da missão %d" % missao)
	if _falhou:
		return
	_apertar(_principal.tela().get_node("Margem/Coluna/Botoes/Controles/Pular"))
	var ver: Button = _principal.tela().get_node("Margem/Coluna/Botoes/Lutar")
	await _esperar(func() -> bool: return ver.is_visible_in_tree(), "o fim da luta")
	if _falhou:
		return
	_apertar(ver)
	await _esperar(func() -> bool: return _principal.tela() is TelaDeResultado, "o resultado")
	if _falhou:
		return
	var leitor: LeitorDaLuta = _servidor.luta_vista()
	print("MISSAO %d %s %d" % [leitor.missao(), leitor.resultado(), leitor.estrelas()])
	_exigir(leitor.missao() == missao and leitor.estrelas() == estrelas, "a missão %d deu %d estrelas, e não %d" % [leitor.missao(), leitor.estrelas(), estrelas])
	_exigir(leitor.resultado() == (&"vitoria" if estrelas > 0 else &"derrota"), "a missão %d deu %s" % [missao, leitor.resultado()])
	_exigir(_texto("Premio") == (tr("RESULTADO_SEM_PREMIO") if premio.is_empty() else premio), "o prêmio é: %s" % _texto("Premio"))
	if estrelas > 0:
		_exigir(_texto("Restam").begins_with(tr("MISSAO_ESTRELAS") % estrelas), "as estrelas da luta são: %s" % _texto("Restam"))


func _proximo() -> Button:
	return _principal.tela().get_node("Margem/Coluna/Botoes/Proximo")


func _texto(nome: String) -> String:
	return (_principal.tela().get_node(CONTEUDO + nome) as Label).text
