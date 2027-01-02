-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
-- SPDX-License-Identifier: GPL-3.0-or-later

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- The `u64` that these bits are. Every `u64` is one of them. -/
noncomputable def word (bits : BitVec 128) : ScalarVal := ⟨.i64, false, truncateBits .i64 bits⟩

/-- For all unsigned 64-bit coordinates, `between` answers yes exactly when
`at` lies between `low` and `high`, both ends included. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::between" id ∧
    ∀ atPos low high : BitVec 128,
      ∃ yes : Bool,
        Returns program id [.scalar (word atPos), .scalar (word low), .scalar (word high)]
          (.bool yes) ∧
        (yes = true ↔ decodeScalar (word low) ≤ decodeScalar (word atPos) ∧
          decodeScalar (word atPos) ≤ decodeScalar (word high))

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
