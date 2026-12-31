use cliente_nucleo::{Area, Corpo, Placa};
use godot::prelude::*;

/// Põe o nome e a vida das peças na tela sem um cobrir o outro.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct ArrumadorDePlacas {}

#[godot_api]
impl ArrumadorDePlacas {
    /// Devolve o centro de cada placa, na ordem recebida. Tudo em pixels da tela.
    ///
    /// `desejados` é onde cada placa gostaria de ficar. Em `naves`, `x` e `y` são o
    /// centro da nave, e `z`, o raio.
    #[func]
    fn arrumar(
        desejados: PackedVector2Array,
        tamanhos: PackedVector2Array,
        naves: PackedVector3Array,
        area: Rect2,
    ) -> PackedVector2Array {
        let mut placas: Vec<Placa> = desejados
            .as_slice()
            .iter()
            .zip(tamanhos.as_slice())
            .map(|(centro, tamanho)| Placa {
                centro: [centro.x, centro.y],
                tamanho: [tamanho.x, tamanho.y],
            })
            .collect();
        let corpos: Vec<Corpo> = naves
            .as_slice()
            .iter()
            .map(|nave| Corpo {
                centro: [nave.x, nave.y],
                raio: nave.z,
            })
            .collect();
        let fim = area.position + area.size;
        let area = Area {
            inicio: [area.position.x, area.position.y],
            fim: [fim.x, fim.y],
        };
        cliente_nucleo::arrumar(&mut placas, &corpos, &area);
        placas
            .iter()
            .map(|placa| Vector2::new(placa.centro[0], placa.centro[1]))
            .collect()
    }
}
