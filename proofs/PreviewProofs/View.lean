-- SPDX-License-Identifier: GPL-3.0-or-later

/-! # What the window shows of the pages

A model of `core/src/view.rs`, written by hand from the code: `cut` finds what a
page and the frame of the window have in common along one side, and `lay` puts
the pages below each other. -/

namespace Preview

/-- `view::cut`: how far into the page, and how long. -/
def cut (page long frame room : Nat) : Option (Nat × Nat) :=
  let start := max page frame
  let stop := min (page + long) (frame + room)
  if start < stop then some (start - page, stop - start) else none

/-- A part lies inside its page and is never longer than the window. So the picture of a part
never needs more memory than the window has points, however large the page is. -/
theorem a_part_fits {page long frame room into size : Nat} (h : cut page long frame room = some (into, size)) :
    0 < size ∧ into + size ≤ long ∧ size ≤ room := by
  unfold cut at h
  dsimp only at h
  split at h
  · simp only [Option.some.injEq, Prod.mk.injEq] at h
    omega
  · cases h

/-- A part has exactly the points that lie in the page and in the frame: none is missing and
none is too many. -/
theorem a_part_is_what_both_have {page long frame room into size : Nat}
    (h : cut page long frame room = some (into, size)) (y : Nat) :
    (page + into ≤ y ∧ y < page + into + size) ↔ (page ≤ y ∧ y < page + long ∧ frame ≤ y ∧ y < frame + room) := by
  unfold cut at h
  dsimp only at h
  split at h
  · simp only [Option.some.injEq, Prod.mk.injEq] at h
    omega
  · cases h

/-- Without a part, page and frame have no point in common. -/
theorem no_part_means_nothing_to_see {page long frame room : Nat} (h : cut page long frame room = none) (y : Nat) :
    ¬ (page ≤ y ∧ y < page + long ∧ frame ≤ y ∧ y < frame + room) := by
  unfold cut at h
  dsimp only at h
  split at h
  · cases h
  · omega

structure Sheet where
  top : Nat
  height : Nat

/-- `Column::new` after the first page, from the end of the one above. -/
def lay (gap : Nat) : Nat → List Nat → List Sheet
  | _, [] => []
  | above, height :: rest => ⟨above + gap, height⟩ :: lay gap (above + gap + height) rest

/-- Every page begins below everything that stands above it. -/
theorem lay_is_below (gap : Nat) : ∀ (heights : List Nat) (above : Nat), ∀ s ∈ lay gap above heights, above + gap ≤ s.top
  | [], _, _, h => by cases h
  | height :: rest, above, s, h => by
    cases h with
    | head => exact Nat.le_refl _
    | tail _ h =>
      have := lay_is_below gap rest (above + gap + height) s h
      omega

/-- No page reaches into the gap before the next one. This is also why a search by halves finds
the pages that are seen: tops and ends only grow. -/
theorem pages_do_not_touch (gap : Nat) : ∀ (heights : List Nat) (above : Nat),
    (lay gap above heights).Pairwise fun a b => a.top + a.height + gap ≤ b.top
  | [], _ => List.Pairwise.nil
  | height :: rest, above => by
    refine List.Pairwise.cons ?_ (pages_do_not_touch gap rest _)
    intro s h
    exact lay_is_below gap rest (above + gap + height) s h

/-- `Column::place`, then `Column::top`: how far down a page, in parts of 65,536, and back. -/
def down (into height : Nat) : Nat := into * 65536 / height
def back (down height : Nat) : Nat := height * down / 65536

/-- A place that is kept never lies below where the person was, and never outside the page. -/
theorem a_place_stays {into height : Nat} (inside : into ≤ height) : back (down into height) height ≤ into := by
  unfold back down
  have h : height * (into * 65536 / height) ≤ into * 65536 := Nat.mul_div_le _ _
  omega

end Preview
