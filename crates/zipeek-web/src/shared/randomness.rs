pub(crate) fn random_seed() -> Result<u64, String> {
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).map_err(|error| format!("Randomness unavailable: {error}"))?;
    Ok(u64::from_le_bytes(bytes))
}

pub(crate) fn random_index(limit: usize) -> Result<usize, String> {
    if limit == 0 {
        return Err("Cannot sample an empty range".to_owned());
    }
    let bound = u64::try_from(limit).map_err(|error| error.to_string())?;
    let threshold = bound.wrapping_neg() % bound;
    loop {
        let sample = random_seed()?;
        if sample >= threshold {
            return Ok((sample % bound) as usize);
        }
    }
}

pub(crate) fn random_bool() -> Result<bool, String> {
    Ok(random_seed()? & 1 != 0)
}

