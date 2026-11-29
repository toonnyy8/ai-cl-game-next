;;;; draw.lisp — drives the frozen native image (built with tools/port/oracle/stubs-draw.c) through one draw scene of the draw key
;;;; (docs/bevy/M3A_NOTES.md §1; gen.py draw runs it, twice per scene):
;;;;   env LD_PRELOAD=build/simgate/muslm.so DRAW_FRAMES=... DRAW_OUT=... [DRAW_W DRAW_H DRAW_DPR] \
;;;;     $ECL_HOST --norc --load tools/port/oracle/draw.lisp -- build/oracle/draw-img/duel.fas BUDGET CMD...
;;;;   (or the CMDs in env DRAW_CMDS, space separated, and only BUDGET on argv: what gen.py does since M4a, *DW-CMDS*' comment)
;;;; Starts as the page does (SG-INIT), names every mesh made so far, then runs real frames (ENGINE::%FRAME: drawn, not turbo). A CMD is
;;;; "C" (debug command C, queued before frame 0: it runs at the first frame's start, from the title) or "F:C" (queued before frame F).
;;;; When the recorder has written its file (it sets DRAW_DONE=1) the meshes made since are named too and it exits 0. Exit 4: BUDGET
;;;; frames ran out first; exit 3: %FRAME stopped.
;;;; Lines (stdout, besides the game's own log):
;;;;   draw mesh <id> <verts> <path>   per mesh: the shortest path to its MESH struct from a special variable of DUEL / ENGINE (BFS over
;;;;                                   conses, general vectors, hash tables (keys sorted by their printed form) and structure slots),
;;;;                                   (none: no line; gen.py names it "?" and fails); those made at startup first, then those made
;;;;                                   while it ran
;;;;   draw seed <frame> <seed>        *MATCH-SEED* at frame 0 and whenever it changes (after that frame)
;;;;   draw f <frame> <tick> <match-tick> <flow> <cine> <cf> <held> <hitstop> <slowmo>   after each frame: ENGINE::*TICK*, *MATCH-TICK*,
;;;;                                   *FLOW*, the running cinematic's name and frame (- -1: none), 1 when debug-held (CINE-HELD-P),
;;;;                                   ENGINE::*HITSTOP*, (ENGINE::SLOWMO-SCALE NIL) (1.0: no slow motion)
;;;;   draw inputs start|end render-scale R pixel-lights N scene-scale-cap C msaa M coarse B one-hand B   the fixed inputs, read
;;;;                                   after SG-INIT and at the end
;;;;   draw vpad <n> records           at the end, when DRAW_VPAD is set
;;;; (the recorder's own lines start "draw: ", stubs-draw.c's header.)
;;;; The float traps are off (EXT:TRAP-FPE T NIL before SG-INIT), as in the browser (wasm never traps).
;;;; DRAW_VPAD (M3b Task 1, docs/bevy/M3B_NOTES.md §1): the human sides' vpads, as each side read them. P1-READER / P2-READER
;;;; (fighter.lisp; the vpad's READER, called once per sim step by PILOT-SYSTEM's VPAD-BEGIN-STEP! (fighter.lisp) or, on a step
;;;; without a sim frame (intro, cinematic, hitstop, slow motion), by main.lisp PILOT-READ) are wrapped before SG-INIT (SPAWN-FIGHTER
;;;; stores #'P1-READER, looked up through the symbol at the spawn), and each read is recorded right after it. The file (little-endian),
;;;; written only once a read happened: "SDVPD1\0\0", then per read: u32 frame (the stub's r_frame count, the frame the step runs in),
;;;; u32 *MATCH-TICK* (the step's), u32 side (0 P1-READER, 1 P2-READER), u32 buttons (bit i = DOWNS[i] of *VPAD-ACTIONS*: 0 :mod
;;;; 1 :quick 2 :flash 3 :sig 4 :guard 5 :breaker 6 :kikon 7 :step 8 :awaken), f32 sx, f32 sy (the stick).
(load (merge-pathnames "../../simgate/prelude.lisp" (directory-namestring *load-truename*)) :verbose nil)
(in-package :duel)

(defparameter *dw-args* (rest cl-user::*sg-args*))
(defparameter *dw-budget* (parse-integer (first *dw-args*)))
(defparameter *dw-cmds*   ; ((frame . cmd) ...)
  ;; (M4a Task 1) the CMDs from env DRAW_CMDS (space separated; gen.py passes them so), read here, after the fas is loaded; else from
  ;; argv. Argv's strings are made before the fas loads, so their length moves the keyword symbols' addresses and with them the order
  ;; of *WEAPONS*' EQ table, i.e. the startup's weapon mesh ids (69 commands on argv: mesh 1 was ZANKA's, not KAZESHINI's)
  (mapcar (lambda (s) (let ((i (position #\: s)))
                        (if i (cons (parse-integer s :end i) (parse-integer s :start (1+ i))) (cons 0 (parse-integer s)))))
          (let ((env (ext:getenv "DRAW_CMDS")))
            (if (and env (plusp (length env)))
                (loop with at = 0 for sp = (position #\Space env :start at)
                      for w = (subseq env at sp) when (plusp (length w)) collect w while sp do (setf at (1+ sp)))
                (rest *dw-args*)))))

;;; ---------------------------------------------------------------- the meshes' names
(defvar *dw-named* (make-hash-table) "mesh id -> T once its line is printed.")

(defun dw-key-string (k) (let ((*print-pretty* nil) (*package* (find-package :duel))) (prin1-to-string k)))

(defun dw-path (node)
  "NODE = (object parent label): the labels from the root down."
  (let ((parts nil))
    (loop for n = node then (second n) while n do (push (third n) parts))
    (format nil "~{~a~}" parts)))

(defun dw-children (x fn)
  "FN (child label) for each child of X the walk follows."
  (typecase x
    (cons (loop for c = x then (cdr c) for i from 0
                while (consp c) do (funcall fn (car c) (format nil "[~d]" i))
                finally (when c (funcall fn c "."))))
    (string nil)
    ((and vector (not simple-array)) (when (eq (array-element-type x) t) (dotimes (i (length x)) (funcall fn (aref x i) (format nil "[~d]" i)))))
    (simple-vector (dotimes (i (length x)) (funcall fn (svref x i) (format nil "[~d]" i))))
    (hash-table (let ((ks nil))
                  (maphash (lambda (k v) (push (cons (dw-key-string k) v) ks)) x)
                  (dolist (kv (sort ks #'string< :key #'car)) (funcall fn (cdr kv) (format nil "{~a}" (car kv))))))
    (structure-object (dolist (s (clos:class-slots (class-of x)))
                        (let ((n (clos:slot-definition-name s)))
                          (when (slot-boundp x n) (funcall fn (slot-value x n) (format nil ".~a" (symbol-name n)))))))))

(defun dw-name-meshes ()
  "Print a line for every mesh not named yet (the shortest path from a special variable, else ?)."
  (let ((seen (make-hash-table :test 'eq)) (queue nil) (tail nil) (found (make-hash-table)) (roots nil))
    (flet ((push-node (obj parent label)
             (unless (or (null obj) (symbolp obj) (numberp obj) (characterp obj) (functionp obj) (gethash obj seen))
               (setf (gethash obj seen) t)
               (let ((cell (list (list obj parent label))))
                 (if tail (setf (cdr tail) cell tail cell) (setf queue cell tail cell))))))
      (dolist (p '(:duel :engine))
        (do-symbols (s p) (when (and (eq (symbol-package s) (find-package p)) (boundp s) (not (constantp s))) (push s roots))))
      (dolist (s (sort (remove-duplicates roots) #'string< :key #'dw-key-string))
        (push-node (symbol-value s) nil (dw-key-string s)))
      (loop while queue
            do (let* ((node (pop queue)) (x (first node)))
                 (when (null queue) (setf tail nil))
                 (if (typep x 'engine::mesh)
                     (unless (gethash (engine::mesh-id x) found) (setf (gethash (engine::mesh-id x) found) (cons x node)))
                     (dw-children x (lambda (c label) (push-node c node label)))))))
    (let ((ids nil))
      (maphash (lambda (id v) (declare (ignore v)) (push id ids)) found)
      (dolist (id (sort ids #'<))
        (unless (gethash id *dw-named*)
          (setf (gethash id *dw-named*) t)
          (destructuring-bind (m . node) (gethash id found)
            (format t "draw mesh ~d ~d ~a~%" id (engine::mesh-count m) (dw-path node))))))))

;;; ---------------------------------------------------------------- the scene
(defun dw-inputs (when)
  (format t "draw inputs ~a render-scale ~a pixel-lights ~a scene-scale-cap ~a msaa ~a coarse ~a one-hand ~a~%" when
          engine::*render-scale* engine::*pixel-lights* engine::*scene-scale-cap* engine::*msaa-samples* *coarse* *one-hand*))

;;; ---------------------------------------------------------------- the human vpad (DRAW_VPAD, the header)
(defvar *dw-frame* 0 "The frame running now (the stub's r_frame count).")
(defvar *dw-vpad* nil) (defvar *dw-vpad-n* 0)
(defvar *dw-vpad-path* (let ((p (ext:getenv "DRAW_VPAD"))) (and p (plusp (length p)) p)))
(defun dw-u32 (s x) (dotimes (i 4) (write-byte (ldb (byte 8 (* 8 i)) x) s)))
(defun dw-vpad-record (side vp)
  (when *dw-vpad-path*
    (unless *dw-vpad*
      (setf *dw-vpad* (open *dw-vpad-path* :direction :output :element-type '(unsigned-byte 8) :if-exists :supersede))
      (dolist (b '(83 68 86 80 68 49 0 0)) (write-byte b *dw-vpad*)))   ; "SDVPD1\0\0"
    (let ((bits 0) (d (engine::vpad-downs vp)))
      (dotimes (i (length d)) (when (= 1 (aref d i)) (setf bits (logior bits (ash 1 i)))))
      (dolist (x (list *dw-frame* *match-tick* side bits (si:single-float-bits (engine::vpad-sx vp)) (si:single-float-bits (engine::vpad-sy vp))))
        (dw-u32 *dw-vpad* x)))
    (incf *dw-vpad-n*)))
(let ((p1 (fdefinition 'p1-reader)) (p2 (fdefinition 'p2-reader)))
  (setf (fdefinition 'p1-reader) (lambda (vp) (prog1 (funcall p1 vp) (dw-vpad-record 0 vp)))
        (fdefinition 'p2-reader) (lambda (vp) (prog1 (funcall p2 vp) (dw-vpad-record 1 vp)))))

(ext:trap-fpe t nil)   ; the browser's float semantics: wasm never traps (an invalid op, 0/0, overflow: a NaN / inf, no condition). ECL traps
                       ; them natively by default: SELECT's LM-SEL-LAYOUT raised FLOATING-POINT-INVALID-OPERATION on its first frame (M3B_NOTES §1).
                       ; A scene that never raised one (every M3a scene: a trap would have stopped it) computes the same with the traps off.
(cl-user::sg-init)
(dw-inputs "start")
(dw-name-meshes)
(let ((seed nil))
  (dotimes (f *dw-budget*)
    (setf *dw-frame* f)
    (dolist (c *dw-cmds*) (when (= (car c) f) (engine::simgate-cmd (cdr c))))
    (unless (engine::%frame) (ext:quit 3))
    (unless (eql seed *match-seed*) (setf seed *match-seed*) (format t "draw seed ~d ~d~%" f seed))
    (format t "draw f ~d ~d ~d ~a ~a ~d ~a ~d ~a~%" f engine::*tick* *match-tick* *flow* (if *cine* (cine-name *cine*) "-")
            (if *cine* (cine-cf *cine*) -1) (if (cine-held-p) 1 0) engine::*hitstop* (engine::slowmo-scale nil))
    (when (ext:getenv "DRAW_DONE")
      (dw-inputs "end")
      (dw-name-meshes)
      (when *dw-vpad* (close *dw-vpad*))
      (when *dw-vpad-path* (format t "draw vpad ~d records~%" *dw-vpad-n*))
      (finish-output)
      (ext:quit 0))))
(ext:quit 4)
