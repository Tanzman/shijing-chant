# Shijing render outputs

All rendered files belong under a folder named with the poem's web ID:

    shijing_out/<WebId>/

Examples:

    shijing_out/Guanju/
    shijing_out/GeTan/

Keep every WAV, TELE, Melody JSON and subtitle timing revision from the same render
under that poem's folder. Use a new basename for each render; do not overwrite an
earlier accepted version. A test output can use:

    GeTan_test01.wav
    GeTan_test01.tele
    GeTan_test01.melody.json

Only an approved, listening-checked revision is copied into public/shows/<WebId>/
for the website. Generated media under shijing_out is ignored by Git; this README
defines the convention.
