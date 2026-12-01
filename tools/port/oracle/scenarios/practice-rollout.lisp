;;;; A PRACTICE trace (M5 Task 1, Review Focus 1, M5-R3; docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-rollout
;;;; with record.lisp's vs driver (its timeline entries, record.lisp REC-RUN-VS). PRACTICE under the CPU's rollouts: debug 2804 (a human
;;;; Ichigo against the dummy Ichigo), 2832 (DUMMY CPU: the NORMAL Ichigo CPU, whose full-sim jobs search against the human), then the
;;;; pause's P1 AWAKEN row one step left (E pause :P1-AW -1: DRIVE FULL; he is not awakened, so PRACTICE-AW-APPLY! fills his gauge and
;;;; leaves aw-done NIL), HP REFILL AUTO (the default). P1 presses J every 45 frames and SP every 130 for 1300 frames and Mod+P (his
;;;; awakening) once, at frame 700. *PRACTICE* is outside the snapshot: a rollout whose stand-in brain awakens him writes aw-done T into
;;;; the live match while he is not awakened there (the leak M5-R3 keeps as a Lisp bug), so his own awakening at frame 700 gets no SPIRIT
;;;; DRIVE from the row (M5_NOTES §1 gives the ticks).
(:seed 1729
 :matches ((:cmd 2804 :frames 1) (:cmd 2832 :frames 1)
           (:pause :p1-aw -1 :frames 1300
            :at ((20 :j) (60 :sp) (65 :j) (110 :j) (155 :j) (190 :sp) (200 :j) (245 :j) (290 :j) (320 :sp) (335 :j) (380 :j) (425 :j) (450 :sp) (470 :j) (515 :j) (560 :j) (580 :sp) (605 :j) (650 :j) (695 :j) (700 :awaken) (710 :sp) (740 :j) (785 :j) (830 :j) (840 :sp) (875 :j) (920 :j) (965 :j) (970 :sp) (1010 :j) (1055 :j) (1100 :j) (1100 :sp) (1145 :j) (1190 :j) (1230 :sp) (1235 :j) (1280 :j)))))
