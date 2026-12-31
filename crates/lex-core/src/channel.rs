//! El canal directo entre el pack de LeX y el cliente.
//!
//! El pack llama a una consulta normal del juego con un número mágico delante.
//! Sin el cliente da siempre 0; con él, llega aquí con los datos del jugador y
//! la respuesta vuelve al pack en el mismo instante.

/// Consulta que hace de mensajero.
pub const CARRIER: &str = "query.approx_eq";
pub const MAGIC: f32 = 31337.25;
/// Cambia cuando cambia lo que se dicen el paquete y el cliente. Con una mitad
/// justa no hay redondeos al leerla.
pub const VERSION: f32 = 0.875;

/// Saludo: (`VERSION`, sello de la lista de cosméticos) → 1.
pub const HELLO: u32 = 1;
/// Cada jugador que se dibuja, en cada fotograma. Responde qué vida enseñar.
pub const PLAYER: u32 = 2;
/// Lo que solo se sabe de ti. Responde lo que te queda de estar rojo por un
/// golpe: de 10 a 0, en medio segundo.
pub const LOCAL: u32 = 3;
/// (ranura, 0) → cosmético puesto + 1 (1 = ninguno, 0 = lo que traiga el pack).
/// (ranura, 1, segundos) → cuántos dibujos tiene su animación, en centenas, más el que toca.
/// (ranura de un arma, 2, si es tuya) → su diseño, desde 1; 0 = la del juego.
pub const EQUIPPED: u32 = 4;
/// (cuál, componente) → 1 + valor, o 0 para lo que traiga el pack.
pub const VALUE: u32 = 5;
/// (0) → número de baja; (1, 2, 3) → dónde ha caído: sus pies, contados desde la
/// posición que mandas tú en [`PLAYER`], con los ejes del mundo. (4) → número de
/// muertes tuyas que el juego no cuenta como tales, o 0: en muchos servidores
/// nadie se muere, te quitan de en medio. (5) → hacia qué lado miras, en grados: en
/// primera persona las consultas del pack lo dan a cero.
pub const KILL: u32 = 6;
/// Lo mismo (0–3) con cada golpe tuyo que hace daño, donde se ve: ahí tiene que
/// estar el suelo del efecto. (4) → a qué tamaño: de cerca, más pequeño, para que
/// ocupe siempre lo mismo en la pantalla.
pub const HIT: u32 = 7;
/// (cuál) → un valor de la postura de tu mascota. Detrás del último, lo que hace falta para
/// verla con tus ojos, que al pack el juego no se lo cuenta: los grados que miras hacia
/// abajo, lo que han bajado tus ojos al agacharte, y lo que se encoge lo que se dibuja con
/// tu mano, que lleva su propia lente.
pub const POSE: u32 = 8;
pub const POSE_TILT: usize = 96;
pub const POSE_DROP: usize = 97;
pub const POSE_LENS: usize = 98;
/// Cada flecha que se dibuja, en cada fotograma. (0, x, y, z) → con qué diseño la has
/// tirado, desde 1; 0 si no es tuya. (1) → lo rápido que va, de 0 a 1.
pub const ARROW: u32 = 9;

/// Es un muñeco de la interfaz. Algunos no tienen jugador detrás: preguntar
/// cualquier cosa sobre ellos da un error en cada fotograma, y el juego lo
/// apunta entero en su registro hasta ir a tirones.
pub const DOLL: &str = "(query.is_in_ui || (variable.is_paperdoll ?? 0))";

/// Marcas que van juntas en un solo número.
pub mod flag {
    pub const UI: u32 = 1;
    pub const DOLL: u32 = 2;
    pub const FIRST_PERSON: u32 = 4;
    pub const MAP: u32 = 8;
    pub const INVISIBLE: u32 = 16;
    pub const SNEAKING: u32 = 32;
    pub const ALIVE: u32 = 64;
    pub const ON_GROUND: u32 = 128;
}

/// Lo que manda [`PLAYER`], en este orden.
pub const PLAYER_ARGS: [&str; 11] = [
    "query.is_local_player",
    "query.position(0)",
    "query.position(1)",
    "query.position(2)",
    "query.health",
    "query.max_health",
    // Ver `flag`.
    "query.is_in_ui + (variable.is_paperdoll ?? 0) * 2 + (variable.is_first_person ?? 0) * 4 + (variable.map_face_icon ?? 0) * 8 + query.is_invisible * 16 + query.is_sneaking * 32 + query.is_alive * 64 + query.is_on_ground * 128",
    "query.body_y_rotation",
    "query.distance_from_camera",
    // Material de cada pieza + 1, en base 16.
    "(query.armor_texture_slot(0) + 1) + (query.armor_texture_slot(1) + 1) * 16 + (query.armor_texture_slot(2) + 1) * 256 + (query.armor_texture_slot(3) + 1) * 4096",
    "query.life_time",
];

/// Lo que manda [`LOCAL`], en este orden. Nada de esto puede dar error: el juego
/// apunta cada uno en su registro, en cada fotograma, y eso lo frena todo.
pub const LOCAL_ARGS: [&str; 10] = [
    // Hacia dónde miras, por si no se puede leer del juego. `camera_rotation` no
    // vale: con un jugador siempre da cero.
    "query.target_x_rotation",
    "query.target_y_rotation + query.body_y_rotation",
    // Desgaste de dos piezas por número.
    "query.armor_damage_slot(0) + query.armor_damage_slot(1) * 1024",
    "query.armor_damage_slot(2) + query.armor_damage_slot(3) * 1024",
    "query.ground_speed",
    "query.vertical_speed",
    "query.day",
    "query.time_of_day",
    "query.is_item_equipped('off_hand')",
    // Lo que te queda de usar lo que llevas en la mano: al tensar un arco, más de cero.
    "query.main_hand_item_use_duration",
];

/// Valores que los módulos cambian en vivo ([`VALUE`]).
pub mod value {
    /// Color de golpe: rojo, verde, azul, fuerza.
    pub const HIT: u32 = 0;
    /// Caja de golpe de los demás: rojo, verde, azul, opacidad.
    pub const HITBOX: u32 = 1;
    /// Cómo se dibuja: la tuya en tercera persona, la raya de los ojos, la de la
    /// mirada y el grosor de las líneas a un bloque de distancia.
    pub const HITBOX_HOW: u32 = 2;
    /// Interruptores: 0 física de capa, 1 nombre en F5, 2 estilo de los corazones.
    pub const SWITCH: u32 = 3;
    /// Lo que llevas en cada mano, en primera persona: tamaño y cuánto se aparta
    /// a un lado, arriba y adelante, en dieciseisavos de bloque + [`HAND_ZERO`].
    pub const HAND_RIGHT: u32 = 4;
    pub const HAND_LEFT: u32 = 5;
    /// Tamaño en cada mano, visto desde fuera: derecha, izquierda.
    pub const HAND_OUT: u32 = 6;
    /// El canal no lleva números negativos.
    pub const HAND_ZERO: f32 = 64.0;
    /// Cómo es tu skin: si los brazos son de los finos, para estrechar lo que se lleva en
    /// ellos, y lo que se apartan los ojos de la altura normal, sumado a [`EYES_ZERO`].
    pub const ARMS: u32 = 7;
    pub const EYES_ZERO: f32 = 8.0;
    /// Tus armas: 0, si dejan una estela al golpear.
    pub const WEAPON: u32 = 8;
    pub const COUNT: usize = 9;
}

/// En [`PLAYER_ARGS`]: las marcas, hacia dónde mira el cuerpo, lo lejos que está de
/// la cámara y el reloj, que cuenta también la parte de tic que ya ha pasado.
pub const FLAGS: usize = 6;
pub const BODY: usize = 7;
pub const FAR: usize = 8;
pub const LIFE: usize = 10;

/// Escribe una consulta del canal en el idioma del pack.
pub fn ask(channel: u32, args: &[&str]) -> String {
    let mut out = format!("{CARRIER}({MAGIC}, {channel}");
    for a in args {
        out += ", ";
        out += a;
    }
    out + ")"
}

/// Vida que se enseña sobre un jugador: 0 nada, 1 + vida, o 101 + vida si es
/// calculada. Por cada línea de más que tenga su nombre, otros `PER_LINE`.
pub fn plate(health: f32, estimated: bool, lines: u8) -> f32 {
    health.ceil().clamp(0.0, 40.0) + if estimated { 101.0 } else { 1.0 } + f32::from(lines.saturating_sub(1)) * PER_LINE
}
pub const PER_LINE: f32 = 1000.0;
