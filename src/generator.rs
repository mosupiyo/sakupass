use rand::{
    RngExt, SeedableRng,
    rngs::{StdRng, SysRng},
};

pub const MIN_LENGTH: usize = 4;
pub const MAX_LENGTH: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharacterOptions {
    pub uppercase: bool,
    pub lowercase: bool,
    pub numbers: bool,
    pub symbols: bool,
}

impl CharacterOptions {
    pub const ALL: Self = Self {
        uppercase: true,
        lowercase: true,
        numbers: true,
        symbols: true,
    };
}

const CHARSETS: [&[u8]; 4] = [
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    b"abcdefghijklmnopqrstuvwxyz",
    b"0123456789",
    b"!@#$%^&*()_+-=[]{}|;:,.<>?",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Required(CharacterOptions),
    FullyRandom,
}

impl Mode {
    fn character_rules(self) -> (Vec<u8>, Vec<&'static [u8]>) {
        match self {
            Self::FullyRandom => (CHARSETS.concat(), Vec::new()),
            Self::Required(enabled) => {
                let required: Vec<_> = CHARSETS
                    .into_iter()
                    .zip([
                        enabled.uppercase,
                        enabled.lowercase,
                        enabled.numbers,
                        enabled.symbols,
                    ])
                    .filter_map(|(chars, on)| on.then_some(chars))
                    .collect();
                (required.concat(), required)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum GenerateError {
    InvalidSettings,
    RandomnessUnavailable,
}

pub fn generate_password(length: usize, mode: Mode) -> Result<String, GenerateError> {
    let (pool, required) = mode.character_rules();
    if pool.is_empty() || !(MIN_LENGTH..=MAX_LENGTH).contains(&length) || length < required.len() {
        return Err(GenerateError::InvalidSettings);
    }

    // 乱数源の障害を呼び出し元で扱えるよう、生成ごとに初期化する。
    let mut rng =
        StdRng::try_from_rng(&mut SysRng).map_err(|_| GenerateError::RandomnessUnavailable)?;
    // 条件を満たす文字列の出現確率が偏らないよう、足りない文字種があれば全体を引き直す。
    loop {
        let password: String = (0..length)
            .map(|_| char::from(pool[rng.random_range(0..pool.len())]))
            .collect();
        if required
            .iter()
            .all(|group| password.bytes().any(|c| group.contains(&c)))
        {
            return Ok(password);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fully_random_allows_all_characters_without_requirements() {
        let (pool, required) = Mode::FullyRandom.character_rules();
        assert_eq!(pool, CHARSETS.concat());
        assert!(required.is_empty());
        for length in MIN_LENGTH..=MAX_LENGTH {
            let password = generate_password(length, Mode::FullyRandom).unwrap();
            assert_eq!(password.len(), length);
            assert!(password.bytes().all(|c| pool.contains(&c)));
        }
    }

    #[test]
    fn respects_every_length_and_character_selection() {
        for mask in 1..16 {
            let enabled = CharacterOptions {
                uppercase: mask & 1 != 0,
                lowercase: mask & 2 != 0,
                numbers: mask & 4 != 0,
                symbols: mask & 8 != 0,
            };
            for length in MIN_LENGTH..=MAX_LENGTH {
                let password = generate_password(length, Mode::Required(enabled)).unwrap();
                assert_eq!(password.len(), length);
                for (i, group) in CHARSETS.into_iter().enumerate() {
                    let on = mask & (1 << i) != 0;
                    assert_eq!(password.bytes().any(|c| group.contains(&c)), on);
                }
                assert!(
                    password
                        .bytes()
                        .all(|c| CHARSETS.iter().any(|g| g.contains(&c)))
                );
            }
        }
    }

    #[test]
    fn rejects_invalid_settings() {
        assert_eq!(
            generate_password(12, Mode::Required(CharacterOptions::default())).err(),
            Some(GenerateError::InvalidSettings)
        );
        for mode in [Mode::FullyRandom, Mode::Required(CharacterOptions::ALL)] {
            for length in [MIN_LENGTH - 1, MAX_LENGTH + 1] {
                assert_eq!(
                    generate_password(length, mode).err(),
                    Some(GenerateError::InvalidSettings)
                );
            }
        }
    }

    #[test]
    fn symbols_can_be_excluded() {
        let settings = Mode::Required(CharacterOptions {
            symbols: false,
            ..CharacterOptions::ALL
        });
        let password = generate_password(12, settings).unwrap();
        assert!(password.bytes().all(|c| c.is_ascii_alphanumeric()));
    }
}
