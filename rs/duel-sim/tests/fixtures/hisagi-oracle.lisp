;;;; hisagi-oracle.lisp — the answer key of tests/hisagi.rs `form_change_clears_the_chain` (M4a Task 4, Review Focus 1: every HSS slot
;;;; and HS-HASH's string after six form changes, lines a0-f2) and `kubikake_cine_step_events` (首掛, the one cinematic of his no kit
;;;; plays, so no trace keys its step events: both actors' x y z yaw after each of its frames that moves one, lines k<cf>). Usage (from
;;;; the repo root, as strat-judge-dump.lisp):
;;;;   LD_PRELOAD=build/simgate/muslm.so $ECL_HOST --norc --load rs/duel-sim/tests/fixtures/hisagi-oracle.lisp -- build/simgate/duel.fas
(load "tools/simgate/prelude.lisp" :verbose nil)
(in-package :duel)
(cl-user::sg-init)
(defun dump (tag e)
  (let ((st (hs e)) (f (fighter e)))
    (format t "~a form ~a state ~a | ~a ~,4f ~,4f ~a ~d ~d ~d ~a ~d ~a ~a ~a ~d ~a ~a ~a ~a ~,3f ~d ~a ~a ~a ~a ~d ~d ~a ~d ~d ~,4f | ~a~%"
            tag (fighter-form f) (fighter-state f)
            (hss-state st) (aref (hss-anchor st) 0) (aref (hss-anchor st) 1) (hss-anchored st) (hss-out-t st) (hss-ret-t st) (hss-throw-t st)
            (hss-kaza st) (hss-charge st) (hss-kstr st) (hss-kz-let st) (hss-leapt st) (hss-zan st) (hss-zan-pend st) (hss-route-tip st)
            (hss-tip-hit st) (hss-tip-now st) (hss-sp-x st) (hss-throw-n st) (hss-bound st) (hss-bind-arm st) (hss-unbind st) (hss-gather st)
            (hss-even-a st) (hss-even-b st) (hss-kin st) (hss-kin-t st) (hss-bind-from st) (hss-aim-yaw st) (hs-hash e))))
(defun dirty (e)
  (let ((st (hs e)))
    (setf (hss-state st) :out (hss-out-t st) 3 (hss-ret-t st) 2 (hss-anchored st) t (hss-charge st) 7 (hss-kstr st) t (hss-kz-let st) t
          (hss-leapt st) t (hss-zan st) 100 (hss-zan-pend st) t (hss-gather st) t (hss-kin st) t (hss-kin-t st) 5 (hss-throw-n st) 4
          (hss-route-tip st) t (hss-tip-hit st) t (hss-tip-now st) t (hss-sp-x st) 1.69 (hss-kaza st) t (hss-throw-t st) 9)
    (hs-anchor! e 1.5 -2.0)))
(defun steps (n) (dotimes (i n) (sim-step-lean)))
;; 1 the awakening (its cinematic played) with the sickle out, the windmill's charge, 餘電 ticking, the unlock on
(hisagi-debug 83000) (dirty *p1*) (dump "a0" *p1*)
(awaken! *p1*) (dump "a1" *p1*) (steps 175) (dump "a2" *p1*)
;; 2 the Bankai's AS3 switch: KAKE armed the bind, he is idle: the next tick starts it and changes the form
(hisagi-debug 83011) (dirty *p1*) (setf (hss-bind-arm (hs *p1*)) t) (dump "b0" *p1*) (steps 2) (dump "b1" *p1*)
;; 3 the bind's end: the bind AS3 started 6.5 m off; it runs out, the ranged mode again
(hisagi-debug 83014) (dirty *p1*) (setf (hss-bound (hs *p1*)) t) (dump "c0" *p1*) (steps 120) (dump "c1" *p1*)
;; 4 a Kikon / round reset in the Shikai (RESET-ROUND: the :reset hook)
(hisagi-debug 83000) (dirty *p1*) (reset-round *p1* *p2*) (dump "d1" *p1*) (steps 2) (dump "d2" *p1*)
;; 5 a reset in the ranged mode with the bind armed: the arm survives HS-RESET, the next neutral tick starts the bind
(hisagi-debug 83011) (dirty *p1*) (setf (hss-bind-arm (hs *p1*)) t) (reset-round *p1* *p2*) (dump "e1" *p1*) (steps 2) (dump "e2" *p1*)
;; 6 a reset inside the bind (it goes on)
(hisagi-debug 83012) (dirty *p1*) (reset-round *p1* *p2*) (dump "f1" *p1*) (steps 2) (dump "f2" *p1*)
;; 7 首掛 (HS-KUBIKAKE-CINE) played from 83000's scene: the staging (f0), the heave (f58-81), the pin (f100)
(hisagi-debug 83000)
(defun actors (tag)
  (let ((p (pos-of *p1*)) (q (pos-of *p2*)))
    (format t "~a ~,5f ~,5f ~,5f ~,5f | ~,5f ~,5f ~,5f ~,5f~%" tag (aref p 0) (aref p 1) (aref p 2) (yaw-of *p1*)
            (aref q 0) (aref q 1) (aref q 2) (yaw-of *p2*))))
(start-cine 'hs-kubikake-cine *p1* *p2*) (actors "k0")
(loop for cf from 1 to 101 do (sim-step-lean) when (or (<= 58 cf 81) (= cf 100)) do (actors (format nil "k~d" cf)))
(finish-output)
(ext:quit 0)
