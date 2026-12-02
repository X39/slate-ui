# Phase 6 — View-Model Derive Discussion Log

Discussion record for 2026-12-02. The planning decisions are in [Phase 6 context](06-CONTEXT.md).

The user selected all four areas and approved writing the context after the discussion.

## Field annotations

| Question | Options discussed | Selection |
|---|---|---|
| How do fields opt in? | Explicit property and command annotations, or a single marker that infers the kind | Explicit member kind |
| Which field visibility can opt in? | Any visibility or public fields only | Any visibility |
| Can the derive expose zero members? | Allow an empty model or require a marked field | Allow an empty model |
| Which struct shapes can derive? | Named-field and unit structs, or named-field and tuple structs | Named-field and unit structs |

## Names exposed to SXML

| Question | Options discussed | Selection |
|---|---|---|
| Can a field override its name? | Explicit override or always use the field name | Explicit override |
| How are default names spelled? | Keep Rust spelling or convert to PascalCase | Keep Rust spelling |
| What can an explicit name contain? | Any name the parser accepts or identifier-style names only | The existing SXML member grammar |
| What does `r#type` resolve as? | `type` or `r#type` | Delegated |

## Supported property and command types

| Question | Options discussed | Selection |
|---|---|---|
| Which properties can the derive expose? | `Observable<T>` alone or also custom `DisplayProperty` implementations | Support custom implementations |
| How can authors store a custom property? | Support cloneable and `Rc`-wrapped properties, or require directly stored properties to implement `Clone` | Support cloneable and `Rc`-wrapped properties |
| Can generic models derive? | Support generic models with the required bounds or start with concrete models | Support generic models |
| Which field types can be commands? | Existing command wrapper or support conversions to it | User proposed replacing the wrapper with a public trait for user-defined commands |
| How can closures supply commands? | Automatic implementation for `Fn()`, or an explicit closure adapter | Automatic implementation with `ICommand` as a reference for future capabilities |

## Cargo opt-in

| Question | Options discussed | Selection |
|---|---|---|
| How do consumers enable the derive? | An explicit feature or always available | Dedicated `derive` feature |
| Where do consumers import it? | Re-export from `slate-ui` or a separate macro crate dependency | Re-export from `slate-ui` |
| How do Cargo dependency aliases work? | Automatic resolution or an explicit crate path | Automatic resolution |
| How should the guide present the two paths? | Lead with the derived counter or show both paths side by side | Make the derived counter the standard example and link to a handwritten model |

## Delegated decision

- Strip the `r#` Rust escape from default SXML names.

## Deferred ideas

- Richer command behavior inspired by `ICommand`, including command parameters, querying availability, and observing changes to availability. [Microsoft's ICommand interface](https://learn.microsoft.com/en-us/dotnet/api/system.windows.input.icommand)
