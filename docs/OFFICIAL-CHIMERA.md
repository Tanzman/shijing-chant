# Official CHIMERA dependency

The clean reference checkout is ../chimera-vocal-synth-main. It was restored to CHIMERA
baseline commit 6d836d4 (Initial working baseline) before the mixed working directory
was split.

The custom project imports official source only through:

    @chimera/* -> ../chimera-vocal-synth-main/src/*

Do not edit files under chimera-vocal-synth-main to implement chant features. Put recording
extensions and page-specific behavior under shijing-chant/src/chant-runtime and src/ui/chant.

The ignored file chimera-vocal-synth-main/src/wasm/chimera.wasm is produced from the official
Rust workspace with bun run engine:wasm in this project.
