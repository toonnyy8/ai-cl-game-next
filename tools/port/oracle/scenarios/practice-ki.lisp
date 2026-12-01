;;;; A PRACTICE trace (M5 Task 1, docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-ki with record.lisp's vs driver
;;;; (its timeline entries, record.lisp REC-RUN-VS): tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes (duel-practice-cancel.json) for the pair KI: debug 2801 (PRACTICE, P1 Kenpachi against the dummy Ichigo at GUARD ALL, 2.2 m), P1's keys as written there (a press at the script's offset + 3 frames: the scene command at t, the key 0.05 s + off / 60 later; held 3 ticks), each scene the script's ticks + 36 frames (its 0.6 s gap).
(:seed 1729
 :matches
 (;; KI a J1
  (:cmd 2801 :frames 236 :at ((13 :j)))
  ;; KI b J x5
  (:cmd 2801 :frames 436 :at ((13 :j) (26 :j) (46 :j) (84 :j) (130 :j)))
  ;; KI c NS x3
  (:cmd 2801 :frames 436 :at ((13 :sp) (26 :sp) (62 :sp)))
  ;; KI d NS then SA
  (:cmd 2801 :frames 336 :at ((13 :sp) (26 :j)))
  ;; KI e J then SP (AS)
  (:cmd 2801 :frames 336 :at ((13 :j) (24 :sp)))))
