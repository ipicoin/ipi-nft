//! Unsigned CLI handoffs and observed, successful transaction heights.
mod cli;
mod reader;
use rom::{Action, Builder, Error, Resource};

#[derive(Clone, Resource)]
#[resource(name = "nft-handoffs")]
struct Handoff {
    request: String,
    output: Option<String>,
}

const BIND: Action<Handoff, String> = Action::new("bind", |item, digest| {
    item.output = Some(digest);
    Ok(vec![])
});

#[derive(Clone, Resource)]
#[resource(name = "nft-observations")]
struct Observation {
    chain: String,
    hash: String,
    height: String,
}

fn digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
}

pub fn register(builder: Builder) -> Builder {
    let requests = crate::resource::<Handoff>()
        .action(BIND)
        .validate_transition(|_, old, new| {
            let item = new.ok_or(Error::Denied)?;
            match old {
                None if digest(&item.request) && item.output.is_none() => Ok(()),
                Some(prior)
                    if prior.request == item.request
                        && prior.output.is_none()
                        && item.output.as_deref().is_some_and(digest) =>
                {
                    Ok(())
                }
                _ => Err(Error::Denied),
            }
        });
    let transactions = crate::resource::<Observation>().validate_transition(|_, old, new| {
        let tx = new.ok_or(Error::Denied)?;
        if old.is_some()
            || tx.chain.trim().is_empty()
            || !digest(&tx.hash)
            || !tx
                .height
                .parse::<u64>()
                .is_ok_and(|n| n > 0 && n.to_string() == tx.height)
        {
            return Err(Error::Denied);
        }
        Ok(())
    });
    builder.resource(requests).resource(transactions)
}

pub fn decisions(builder: Builder) -> Builder {
    cli::register(reader::register(builder))
}
