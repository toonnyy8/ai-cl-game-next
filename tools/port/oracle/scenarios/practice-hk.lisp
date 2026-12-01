;;;; A PRACTICE trace (M5 Task 1, docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-hk with record.lisp's vs driver
;;;; (its timeline entries, record.lisp REC-RUN-VS): tests/scripts/duel.py PRACTICE-CANCEL-SCRIPT's scenes (duel-practice-cancel.json) for the pair HK: debug 2806 (PRACTICE, P1 Hisagi against the dummy Kenpachi at GUARD ALL, 2.2 m), P1's keys as written there (a press at the script's offset + 3 frames: the scene command at t, the key 0.05 s + off / 60 later; held 3 ticks), each scene the script's ticks + 36 frames (its 0.6 s gap); then the script's scene g (2810: DUMMY STAND).
(:seed 1729
 :matches
 (;; HK a J1
  (:cmd 2806 :frames 236 :at ((13 :j)))
  ;; HK b J x5
  (:cmd 2806 :frames 436 :at ((13 :j) (26 :j) (57 :j) (105 :j) (164 :j)))
  ;; HK c NS x3
  (:cmd 2806 :frames 436 :at ((13 :sp) (26 :sp) (53 :sp)))
  ;; HK d NS then SA
  (:cmd 2806 :frames 336 :at ((13 :sp) (26 :j)))
  ;; HK e J then SP (AS)
  (:cmd 2806 :frames 336 :at ((13 :j) (32 :sp)))
  ;; g HK NS1 x3 at 2.2 m, DUMMY STAND (control)
  (:cmd 2806 :frames 1)
  (:cmd 2810 :frames 335 :at ((12 :sp) (25 :sp) (45 :sp)))))
