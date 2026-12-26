/* Compile against the installed header and either library variant. */
#include <stdio.h>
#include "liblayout.h"

int main(void)
{
    const char scene[] = "<video input='camera'/>";
    const LLSource source = {640, 360, 1, 1};
    char error[512] = {0};
    LLDocument *doc = ll_parse(LL_ABI, scene, sizeof(scene) - 1,
                               640, 360, 25, 1, error, sizeof(error));
    if (!doc || ll_video_count(doc) != 1 ||
        ll_compile(doc, &source, 1, error, sizeof(error)) != 0 || !ll_scene(doc)) {
        fprintf(stderr, "liblayout failed: %s\n", error);
        ll_destroy(doc);
        return 1;
    }
    puts(ll_scene(doc));
    ll_destroy(doc);
    return 0;
}
