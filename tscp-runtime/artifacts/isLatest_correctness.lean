-- isLatest_correctness.lean
-- Formal verification blueprint for TSCP state transition step logic

def StepRel (g0 g1 : Nat) : Prop :=
  g1 = g0 + 1 ∨ g1 = g0 - 1

theorem isLatest_forward (g0 g1 : Nat) (h : g1 = g0 + 1) : StepRel g0 g1 := by
  left
  exact h

theorem isLatest_backward (g0 g1 : Nat) (h : g1 = g0 - 1) : StepRel g0 g1 := by
  right
  exact h

theorem isLatest_correctness (g0 g1 : Nat) (h : g1 = g0 + 1 ∨ g1 = g0 - 1) : StepRel g0 g1 := by
  cases h with
  | inl h_fwd => exact isLatest_forward g0 g1 h_fwd
  | inr h_bwd => exact isLatest_backward g0 g1 h_bwd
