//! contixion-runtime: Effect の実行とキャンセル。

/// Effect 型。
///
/// Effect<A> は Stream<Item = A> のラッパー。
pub enum Effect<A> {
    None,
    Run(Box<dyn FnOnce() -> A + Send>),
}

impl<A> Effect<A> {
    pub fn none() -> Self {
        Self::None
    }

    pub fn run(f: impl FnOnce() -> A + Send + 'static) -> Self {
        Self::Run(Box::new(f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_none() {
        let _e: Effect<()> = Effect::none();
    }
}
