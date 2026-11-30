;;;; A PRACTICE trace (M5 Task 1, docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-ik with record.lisp's vs driver
;;;; (its timeline entries, record.lisp REC-RUN-VS): tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes (duel-practice-cancel.json) for the pair IK: debug 2803 (PRACTICE, P1 Ichigo against the dummy Kenpachi at GUARD ALL, 2.2 m), P1's keys as written there (a press at the script's offset + 3 frames: the scene command at t, the key 0.05 s + off / 60 later; held 3 ticks), each scene the script's ticks + 36 frames (its 0.6 s gap); then the script's scenes h and h2 (2511: pointer 2, 2814: 6 m, the wave).
(:seed 1729
 :matches
 (;; IK a J1
  (:cmd 2803 :frames 236 :at ((13 :j)))
  ;; IK b J x5
  (:cmd 2803 :frames 436 :at ((13 :j) (26 :j) (57 :j) (106 :j) (158 :j)))
  ;; IK c NS x3
  (:cmd 2803 :frames 436 :at ((13 :sp) (26 :sp) (70 :sp)))
  ;; IK d NS then SA
  (:cmd 2803 :frames 336 :at ((13 :sp) (26 :j)))
  ;; IK e J then SP (AS)
  (:cmd 2803 :frames 336 :at ((13 :j) (32 :sp)))
  ;; h IK pointer 2 x3 (the wave)
  (:cmd 2803 :frames 1)
  (:cmd 2511 :frames 435 :at ((12 :sp) (25 :sp) (41 :sp)))
  ;; h2 IK pointer 2 x3 at 6 m (the wave cancelled)
  (:cmd 2803 :frames 1)
  (:cmd 2814 :frames 1)
  (:cmd 2511 :frames 434 :at ((11 :sp) (24 :sp) (40 :sp)))))
