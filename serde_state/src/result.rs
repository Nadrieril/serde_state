use crate::{DeserializeState, SerializeState};
use std::result::Result as StdResult;

/// Mirror of `std::result::Result`, serialized the same way serde serializes the std type.
#[derive(crate::SerializeState, crate::DeserializeState)]
enum Result<T, E> {
    Ok(T),
    Err(E),
}

impl<State: ?Sized, T, E> SerializeState<State> for StdResult<T, E>
where
    T: SerializeState<State>,
    E: SerializeState<State>,
{
    fn serialize_state<S>(&self, state: &State, serializer: S) -> StdResult<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Ok(x) => Result::<&T, &E>::Ok(x),
            Err(e) => Result::Err(e),
        }
        .serialize_state(state, serializer)
    }
}

impl<'de, State: ?Sized, T, E> DeserializeState<'de, State> for StdResult<T, E>
where
    T: DeserializeState<'de, State>,
    E: DeserializeState<'de, State>,
{
    fn deserialize_state<D>(state: &State, deserializer: D) -> StdResult<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(match Result::deserialize_state(state, deserializer)? {
            Result::Ok(x) => Ok(x),
            Result::Err(e) => Err(e),
        })
    }
}
