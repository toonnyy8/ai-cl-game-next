;;;; A PRACTICE trace (M5 Task 1, docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-hi with record.lisp's vs driver
;;;; (its timeline entries, record.lisp REC-RUN-VS): tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes (duel-practice-cancel.json) for the pair HI: debug 2807 (PRACTICE, P1 Hisagi against the dummy Ichigo at GUARD ALL, 2.2 m), P1's keys as written there (a press at the script's offset + 3 frames: the scene command at t, the key 0.05 s + off / 60 later; held 3 ticks), each scene the script's ticks + 36 frames (its 0.6 s gap); then two scenes the script lacks: 2809 (a fresh scene in the same match) and 2810 then 2811.
(:seed 1729
 :matches
 (;; HI a J1
  (:cmd 2807 :frames 236 :at ((13 :j)))
  ;; HI b J x5
  (:cmd 2807 :frames 436 :at ((13 :j) (26 :j) (54 :j) (94 :j) (149 :j)))
  ;; HI c NS x3
  (:cmd 2807 :frames 436 :at ((13 :sp) (26 :sp) (53 :sp)))
  ;; HI d NS then SA
  (:cmd 2807 :frames 336 :at ((13 :sp) (26 :j)))
  ;; HI e J then SP (AS)
  (:cmd 2807 :frames 336 :at ((13 :j) (32 :sp)))
  ;; (not in the script) 2809: a fresh scene in the same match, then J1
  (:cmd 2809 :frames 236 :at ((13 :j)))
  ;; (not in the script) 2810 then 2811: DUMMY STAND, then GUARD ALL again, then J1
  (:cmd 2810 :frames 1)
  (:cmd 2811 :frames 235 :at ((12 :j)))))
