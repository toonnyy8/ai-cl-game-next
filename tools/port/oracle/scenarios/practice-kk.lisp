;;;; A PRACTICE trace (M5 Task 1, docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-kk with record.lisp's vs driver
;;;; (its timeline entries, record.lisp REC-RUN-VS): tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes (duel-practice-cancel.json) for the pair KK: debug 2800 (PRACTICE, P1 Kenpachi against the dummy Kenpachi at GUARD ALL, 2.2 m), P1's keys as written there (a press at the script's offset + 3 frames: the scene command at t, the key 0.05 s + off / 60 later; held 3 ticks), each scene the script's ticks + 36 frames (its 0.6 s gap); then the script's scenes i, j (2814, 2810, 2812, 2813), k (2815) and its last 2815.
(:seed 1729
 :matches
 (;; KK a J1
  (:cmd 2800 :frames 236 :at ((13 :j)))
  ;; KK b J x5
  (:cmd 2800 :frames 436 :at ((13 :j) (26 :j) (46 :j) (84 :j) (138 :j)))
  ;; KK c NS x3
  (:cmd 2800 :frames 436 :at ((13 :sp) (26 :sp) (62 :sp)))
  ;; KK d NS then SA
  (:cmd 2800 :frames 336 :at ((13 :sp) (26 :j)))
  ;; KK e J then SP (AS)
  (:cmd 2800 :frames 336 :at ((13 :j) (24 :sp)))
  ;; KK f idle 3 s
  (:cmd 2800 :frames 216 :at ())
  ;; i KK J1 at 6 m
  (:cmd 2800 :frames 1)
  (:cmd 2814 :frames 155 :at ((12 :j)))
  ;; j KK STAND J1
  (:cmd 2800 :frames 1)
  (:cmd 2810 :frames 155 :at ((12 :j)))
  ;; j KK GUARD AFTER HIT J x2
  (:cmd 2800 :frames 1)
  (:cmd 2812 :frames 195 :at ((12 :j) (25 :j)))
  ;; j KK CPU, P1 idle
  (:cmd 2800 :frames 1)
  (:cmd 2813 :frames 275 :at ())
  ;; k KK COUNTER J1 + GUARD ALL: NS then SA
  (:cmd 2800 :frames 1)
  (:cmd 2815 :frames 335 :at ((12 :sp) (25 :j)))
  ;; the script's last command: COUNTER back to OFF
  (:cmd 2815 :frames 36 :at ())))
