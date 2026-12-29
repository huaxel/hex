//! TinyASR model picker and Labs strings, kept beside [`super::TRANSLATIONS`]
//! so the French, Portuguese, Russian, Hungarian, and Turkish tables stay
//! under the source cap.

pub(super) const FRENCH: &[(&str, &str)] = &[
    (
        "A tiny model for 75 languages, with punctuation",
        "Un tout petit modèle pour 75 langues, avec ponctuation",
    ),
    ("TinyASR", "TinyASR"),
    (
        "Offer TinyASR, a small model for 75 languages, in the speech model list",
        "Proposez TinyASR, un petit modèle pour 75 langues, dans la liste des modèles vocaux",
    ),
    (
        "{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model",
        "{model} nécessite Labs › TinyASR, Hex utilise donc {fallback} jusqu'à ce que vous l'activiez ou choisissiez un autre modèle",
    ),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    (
        "A tiny model for 75 languages, with punctuation",
        "Um modelo minúsculo para 75 idiomas, com pontuação",
    ),
    ("TinyASR", "TinyASR"),
    (
        "Offer TinyASR, a small model for 75 languages, in the speech model list",
        "Oferece o TinyASR, um pequeno modelo para 75 idiomas, na lista de modelos de voz",
    ),
    (
        "{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model",
        "{model} precisa de Labs › TinyASR, então o Hex usa {fallback} até você ativá-lo ou escolher outro modelo",
    ),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    (
        "A tiny model for 75 languages, with punctuation",
        "Крошечная модель для 75 языков, с пунктуацией",
    ),
    ("TinyASR", "TinyASR"),
    (
        "Offer TinyASR, a small model for 75 languages, in the speech model list",
        "Предлагайте TinyASR, маленькую модель для 75 языков, в списке моделей речи",
    ),
    (
        "{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model",
        "{model} требует Лаборатория › TinyASR, поэтому Hex использует {fallback}, пока вы её не включите или не выберете другую модель",
    ),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    (
        "A tiny model for 75 languages, with punctuation",
        "Apró modell 75 nyelvhez, írásjelekkel",
    ),
    ("TinyASR", "TinyASR"),
    (
        "Offer TinyASR, a small model for 75 languages, in the speech model list",
        "A TinyASR, egy kis 75 nyelvű modell felajánlása a beszédmodell-listában",
    ),
    (
        "{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model",
        "{model} a Labor › TinyASR lehetőséget igényli, ezért a Hex a(z) {fallback} modellt használja, amíg be nem kapcsolja, vagy nem választ másik modellt",
    ),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    (
        "A tiny model for 75 languages, with punctuation",
        "75 dil için noktalamalı küçük bir model",
    ),
    ("TinyASR", "TinyASR"),
    (
        "Offer TinyASR, a small model for 75 languages, in the speech model list",
        "Konuşma modeli listesinde 75 dil için küçük bir model olan TinyASR'yi sunun",
    ),
    (
        "{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model",
        "{model} için Labs › TinyASR gerekli; bu nedenle bunu açana veya başka bir model seçene kadar Hex {fallback} kullanır",
    ),
];
