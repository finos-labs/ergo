use super::format::Format;

pub struct Scalars;

impl Scalars {
    pub fn read(_format: Format, _text: &str) -> Scalars {
        Scalars
    }

    pub fn sentence(&self, _place: &str, _sentence: &str) -> Sentence {
        Sentence
    }
}

pub struct Sentence;

impl Sentence {
    pub fn bytes(&self, _from: usize, _to: usize) -> (usize, usize) {
        (0, 0)
    }
}

#[cfg(test)]
mod tests;
