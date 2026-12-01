;;;; A PRACTICE trace (M5 Task 1, Review Focus 3; docs/bevy/M5_NOTES.md §1), recorded by tools/port/oracle/gen.py as practice-ko with
;;;; record.lisp's vs driver (its timeline entries, record.lisp REC-RUN-VS). A K.O. and RESET POSITION, each with a wave alive: debug 2803
;;;; (a human Ichigo against the dummy Kenpachi), 2810 (DUMMY STAND), 2814 (6 m apart), 2511 (his pointer 2); his NS2 x3 (the wave),
;;;; then debug 2497 (MATCH-OVER on P1's side while the wave flies: PRACTICE restores both rows and RESET-ROUND, no RESULTS: "duel
;;;; practice K.O. -> reset"); then the AWAKEN row to FULL (E pause :P1-AW 1, twice), 6 m and pointer 2 again, the wave again, Mod+P (his
;;;; awakening: its cinematic) and, inside that cinematic, RESET POSITION (E pause :RESET 1: ABORT-CINE, a fresh pair, "duel practice
;;;; reset"), then 120 frames of play.
(:seed 1729
 :matches ((:cmd 2803 :frames 1) (:cmd 2810 :frames 1) (:cmd 2814 :frames 1)
           (:cmd 2511 :frames 480
            :at ((13 :sp) (26 :sp) (42 :sp) (70 :cmd 2497)
                 (200 :pause :p1-aw 1) (201 :pause :p1-aw 1) (228 :cmd 2814) (229 :cmd 2511)
                 (240 :sp) (253 :sp) (269 :sp) (300 :awaken) (325 :pause :reset 1) (400 :j) (420 :j)))))
