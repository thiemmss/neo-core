# Architecture

## Core Boundary

`neo-core` is the family boundary for the Soul and Heart systems.

There is no central Core brain in this repository.

## Soul System

Soul is responsible for:

- identity
- principles
- boundaries
- purpose relevance
- alignment and misalignment evaluation
- deterministic weighted evaluation results

## Heart System

Heart is responsible for:

- affective state
- motivational pressure
- baseline recovery and regulation
- internal conditions
- impulse formation
- deterministic processing from event + Soul evaluation + current Heart state

## Snapshot Rule

`CoreState` is only a combined snapshot of Soul + Heart. It is not a controller, coordinator, or decision-making brain.

## Downstream Relationship

- `neo-mind` should consume Soul and Heart outputs.
- `neo-daemon` can later host Soul, Heart, and Mind as runtime systems.
- `neo-desktop` should communicate with the daemon only.
