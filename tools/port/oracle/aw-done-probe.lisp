;;;; aw-done-probe.lisp — a side run, not a key file (M5 Task 1, docs/bevy/M5_NOTES.md §1.2): a vs / PRACTICE scenario run as record.lisp's
;;;; plain run plays it (its REC-RUN-VS, no hook, no trace), printing PRACTICE's options record whenever the watched tuple changes at a
;;;; step's end outside a rollout: aw-done (*PRACTICE*'s, which no snapshot holds), P1 awakened, the CPU's full-sim jobs (*MC-JOBS*), the
;;;; AWAKEN row and P1's SPIRIT DRIVE. aw-done turning T while P1 is not awakened is a rollout's write into the live match (M5-R3).
;;;; Usage: LD_PRELOAD=build/simgate/muslm.so ecl-host --norc --load tools/port/oracle/aw-done-probe.lisp -- build/oracle/rec/duel.fas \
;;;;          tools/port/oracle/scenarios/practice-rollout.lisp
(load "tools/simgate/prelude.lisp" :verbose nil)
(load "tools/port/oracle/trace.lisp" :verbose nil)
(in-package :duel)
(with-open-file (in "tools/port/oracle/record.lisp")      ; (record.lisp's definitions only: its top level would record)
  (let ((*package* (find-package :duel)))
    (loop for f = (read in nil in) until (eq f in) when (and (consp f) (eq (car f) 'defun)) do (eval f))))
(defvar *pb* nil)
(defun pb-step ()
  (unless *in-rollout*
    (let ((now (list (po-aw-done *practice*) (and (gauges-awakened (gauges *p1*)) t) (length *mc-jobs*) (po-aw *practice*))))
      (unless (equal now *pb*)
        (format *terminal-io* "probe t=~d flow ~a aw-done ~a awakened ~a jobs ~d aw ~d drive ~,1f~%" *match-tick* *flow*
                (first now) (second now) (third now) (fourth now) (gauges-drive (gauges *p1*)))
        (setf *pb* now)))))
(cl-user::sg-init) (engine::%frame)
(setf *step-hook* #'pb-step)
(let ((*standard-output* (make-broadcast-stream))) (rec-run-vs (second cl-user::*sg-args*)))
(finish-output *terminal-io*)
(ext:quit 0)
