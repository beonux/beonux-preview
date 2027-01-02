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

/-- The `usize` that these bits are. Every `usize` is one of them. -/
noncomputable def word (bits : BitVec 128) : ScalarVal := ⟨.isize, false, truncateBits .isize bits⟩

/-- For all unsigned page numbers, `fits_page` answers yes exactly when
`page` is strictly below both `count` and `limit`. -/
def tells (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::fits_page" id ∧
    ∀ page count limit : BitVec 128,
      ∃ yes : Bool,
        Returns program id [.scalar (word page), .scalar (word count), .scalar (word limit)]
          (.bool yes) ∧
        (yes = true ↔ decodeScalar (word page) < decodeScalar (word count) ∧
          decodeScalar (word page) < decodeScalar (word limit))

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, tells⟩

end Spec

end
