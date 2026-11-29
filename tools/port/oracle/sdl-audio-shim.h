/* sdl-audio-shim.h — the SDL3 audio calls engine/c/audio.c makes, as no-ops, so stubs-draw.c can #include the real mixer into the
   native draw image (docs/bevy/M3B_NOTES.md §1). The SDL3 headers (vendor/sdl3-webgpu/include) declare these functions but no SDL
   library is linked, so each name is a macro here: the "stream" is a dummy pointer (au_open succeeds, au_play / au_stop / au_gain
   run), lock / unlock / put / resume do nothing, and nothing ever calls au_cb (stubs-draw.c calls au_mix itself, by the audio rule).
   Include it right before engine/c/audio.c and #undef every name after it (stubs-draw.c does): the Lisp unit's c-inline code that
   follows in the same C file must see the real declarations. */
static int dr_audio_dummy;
#define SDL_InitSubSystem(flags) (true)
#define SDL_OpenAudioDeviceStream(dev, spec, cb, ud) ((void)(cb), (void)(spec), (SDL_AudioStream *)&dr_audio_dummy)
#define SDL_LockAudioStream(s) ((void)(s))
#define SDL_UnlockAudioStream(s) ((void)(s))
#define SDL_PutAudioStreamData(s, buf, len) ((void)(s), (void)(buf), (void)(len))
#define SDL_ResumeAudioStreamDevice(s) ((void)(s))
#define SDL_GetError() ""
