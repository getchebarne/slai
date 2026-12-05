use crate::cards::CardTemplate;
use crate::cards::make_card_template;
use crate::effect::EffectKind;
use crate::effect::EffectTemplate;
use crate::effect::ScaledAt;
use crate::effect::TARGET_MONSTER_SELECTED;
use crate::entity::CardCostKind;
use crate::entity::PlayRestriction;
use crate::types::CardColor;
use crate::types::CardKind;
use crate::types::CardName;
use crate::types::CardRarity;

// On fatal, permanently gains damage (+3, +5 upgraded)
pub static RITUAL_DAGGER: CardTemplate = make_card_template(
    CardName::RitualDagger,
    CardKind::Attack,
    CardColor::Colorless,
    CardRarity::Special,
    1,
    CardCostKind::Fixed,
    false,
    true,
    false,
    false,
    &[
        EffectTemplate {
            effect_kind: EffectKind::DamagePhysical {
                amount: 15,
                instances: 1,
                lifesteal: false,
                if_poisoned: false,
                block_from_hit: false,
                scaled_at: ScaledAt::Now,
            },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
        EffectTemplate {
            effect_kind: EffectKind::RitualDaggerProc { bump: 3 },
            target_rule: Some(TARGET_MONSTER_SELECTED),
        },
    ],
    &[],
    &[],
    PlayRestriction::Always,
);
// Upgraded: only the on-kill bump grows (3 -> 5); base damage is unchanged
pub static RITUAL_DAGGER_PLUS: CardTemplate = CardTemplate {
    upgraded: true,
    effect_templates_play: {
        let mut effect_templates = RITUAL_DAGGER.effect_templates_play;
        effect_templates[1].effect_kind = EffectKind::RitualDaggerProc { bump: 5 };
        effect_templates
    },
    ..RITUAL_DAGGER
};
