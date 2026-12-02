;;;; A PRACTICE trace (M5 Task 1, docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-ih with record.lisp's vs driver
;;;; (its timeline entries, record.lisp REC-RUN-VS): tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes (duel-practice-cancel.json) for the pair IH: debug 2805 (PRACTICE, P1 Ichigo against the dummy Hisagi at GUARD ALL, 2.2 m), P1's keys as written there (a press at the script's offset + 3 frames: the scene command at t, the key 0.05 s + off / 60 later; held 3 ticks), each scene the script's ticks + 36 frames (its 0.6 s gap).
(:seed 1729
 :matches
 (;; IH a J1
  (:cmd 2805 :frames 236 :at ((13 :j)))
  ;; IH b J x5
  (:cmd 2805 :frames 436 :at ((13 :j) (26 :j) (54 :j) (93 :j) (147 :j)))
  ;; IH c NS x3
  (:cmd 2805 :frames 436 :at ((13 :sp) (26 :sp) (70 :sp)))
  ;; IH d NS then SA
  (:cmd 2805 :frames 336 :at ((13 :sp) (26 :j)))
  ;; IH e J then SP (AS)
  (:cmd 2805 :frames 336 :at ((13 :j) (32 :sp)))
  ;; IH f idle 3 s
  (:cmd 2805 :frames 216 :at ())))
