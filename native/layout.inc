/* Included in vf_libplacebo.c, immediately after scene_eval_dim().
 * The FFmpeg inputs cover video pads only. Static glyph layers are held in
 * mapped RGBA textures for the lifetime of the scene, with no extra AV pad. */
static bool layout_map_label(pl_gpu gpu, pl_tex *tex,
                             const struct pl_source_frame *src, struct pl_frame *out)
{
    const LayoutLabel *label = src->frame_data;
    *out = label->mapped;
    return true;
}

static enum pl_queue_status layout_get_label(pl_input in, struct pl_source_frame *out,
                                              const struct pl_queue_params *params)
{
    LayoutLabel *label = in->user_data;
    *out = (struct pl_source_frame) {
        .pts = label->index++ * label->duration,
        .duration = label->duration,
        .map = layout_map_label,
        .frame_data = label,
    };
    return PL_QUEUE_OK;
}

static int layout_upload_label(LibplaceboContext *s, int i)
{
    uint32_t width, height;
    const uint8_t *pixels = ll_text(s->layout, i, &width, &height);
    LayoutLabel *label = &s->labels[i];
    pl_input stream = s->scene->comp->inputs[s->nb_inputs + i];
    AVFrame *frame;
    int ret;

    if (!pixels || !width || !height || width > LL_MAX_SIDE || height > LL_MAX_SIDE)
        return AVERROR(EINVAL);
    frame = av_frame_alloc();
    if (!frame)
        return AVERROR(ENOMEM);
    frame->format = AV_PIX_FMT_RGBA;
    frame->width = width;
    frame->height = height;
    frame->sample_aspect_ratio = (AVRational){1, 1};
    frame->alpha_mode = AVALPHA_MODE_STRAIGHT;
    frame->color_trc = AVCOL_TRC_IEC61966_2_1;
    frame->color_primaries = AVCOL_PRI_BT709;
    frame->colorspace = AVCOL_SPC_RGB;
    frame->color_range = AVCOL_RANGE_JPEG;

    ret = av_frame_get_buffer(frame, 0);
    if (ret < 0)
        goto done;
    for (unsigned y = 0; y < height; y++)
        memcpy(frame->data[0] + y * frame->linesize[0], pixels + y * width * 4, width * 4);
    if (!pl_map_avframe_ex(s->gpu, &label->mapped, pl_avframe_params(
            .frame = frame, .tex = label->tex))) {
        ret = AVERROR_EXTERNAL;
        goto done;
    }
    s->upload_bytes += (uint64_t) width * height * 4;
    label->valid = 1;
    label->duration = av_q2d(av_inv_q(s->fps));
    stream->user_data = label;
    stream->get_frame = layout_get_label;
done:
    av_frame_free(&frame);
    return ret;
}

static bool layout_dimension(const char *value)
{
    return *value && strlen(value) <= 5 && !value[strspn(value, "0123456789")];
}

static int layout_init(AVFilterContext *ctx)
{
    LibplaceboContext *s = ctx->priv;
    int err, w, h;
    char message[1024];

    if (!s->layout_data || !s->w_expr || !s->h_expr || !s->fps_string) {
        av_log(ctx, AV_LOG_ERROR, "layout requires scene, w, h and fps\n");
        return AVERROR(EINVAL);
    }
    if (s->layout_len <= 0 || s->layout_len > LL_MAX_DOC ||
        !layout_dimension(s->w_expr) || !layout_dimension(s->h_expr) ||
        strlen(s->fps_string) > 15 || s->fps_string[strspn(s->fps_string, "0123456789/")]) {
        av_log(ctx, AV_LOG_ERROR, "Invalid scene size, integer dimensions or rate\n");
        return AVERROR(EINVAL);
    }
    {
        const char *slash = strchr(s->fps_string, '/');
        if (slash && (slash == s->fps_string || !slash[1] || strchr(slash + 1, '/')))
            return AVERROR(EINVAL);
    }
    RET(av_parse_video_rate(&s->fps, s->fps_string));
    RET(scene_eval_dim(ctx, s->w_expr, &w));
    RET(scene_eval_dim(ctx, s->h_expr, &h));
    s->layout = ll_parse(LL_ABI, (const char *)s->layout_data, s->layout_len, w, h,
                         s->fps.num, s->fps.den, message, sizeof(message));
    if (!s->layout) {
        av_log(ctx, AV_LOG_ERROR, "layout parse: %s\n", message);
        return AVERROR(EINVAL);
    }
    s->nb_inputs = ll_video_count(s->layout);
    if (!s->nb_inputs || s->nb_inputs > LL_MAX_LAYERS)
        return AVERROR(EINVAL);
    for (int i = 0; i < s->nb_inputs; i++)
        s->order[i] = i;
    if ((err = ff_mutex_init(&s->order_lock, NULL)))
        return AVERROR(err);
    s->lock_initialized = 1;
    RET(init_common(ctx));
    RET(append_inputs(ctx, s->nb_inputs, &scene_config_input));
    if (!s->inherit_device)
        RET(init_vulkan(ctx, choose_default_device(ctx)));
    return 0;
fail:
    return err;
}

static int layout_resolve(AVFilterContext *ctx)
{
    LibplaceboContext *s = ctx->priv;
    LLSource inputs[LL_MAX_LAYERS];
    char message[1024];
    const char *json;
    int err;

    if (s->nb_inputs <= 0 || s->nb_inputs > FF_ARRAY_ELEMS(inputs))
        return AVERROR(EINVAL);
    for (int i = 0; i < s->nb_inputs; i++) {
        AVFilterLink *link = ctx->inputs[i];
        AVRational sar = link->sample_aspect_ratio;
        if (sar.num <= 0 || sar.den <= 0)
            sar = (AVRational){1, 1};
        inputs[i] = (LLSource){link->w, link->h, sar.num, sar.den};
    }
    if (ll_compile(s->layout, inputs, s->nb_inputs, message, sizeof(message)) < 0) {
        av_log(ctx, AV_LOG_ERROR, "layout resolve: %s\n", message);
        return AVERROR(EINVAL);
    }
    json = ll_scene(s->layout);
    if (!json)
        return AVERROR(EINVAL);
    s->scene = pl_scene_create_json(s->log, json, strlen(json));
    if (!s->scene)
        return AVERROR(EINVAL);
    s->nb_labels = ll_text_count(s->layout);
    if (s->nb_labels < 0 || s->nb_labels > LL_MAX_LAYERS - s->nb_inputs ||
        s->scene->comp->num_inputs != s->nb_inputs + s->nb_labels)
        return AVERROR(EINVAL);
    RET(scene_setup_gpu(ctx));
    if (s->nb_labels) {
        s->labels = av_calloc(s->nb_labels, sizeof(*s->labels));
        if (!s->labels)
            return AVERROR(ENOMEM);
        for (int i = 0; i < s->nb_labels; i++)
            RET(layout_upload_label(s, i));
    }
    return 0;
fail:
    return err;
}

static void layout_uninit(AVFilterContext *ctx)
{
    LibplaceboContext *s = ctx->priv;
    if (s->lock_initialized) {
        ff_mutex_destroy(&s->order_lock);
        s->lock_initialized = 0;
    }
    pl_scene_destroy(&s->scene);
    if (s->labels) {
        for (int i = 0; i < s->nb_labels; i++) {
            LayoutLabel *label = &s->labels[i];
            if (label->valid)
                pl_unmap_avframe(s->gpu, &label->mapped);
            for (int j = 0; j < 4; j++)
                pl_tex_destroy(s->gpu, &label->tex[j]);
        }
        av_freep(&s->labels);
    }
    ll_destroy(s->layout);
    s->layout = NULL;
    libplacebo_uninit(ctx);
}

/* A command maps video inputs to slots. Commit only a complete permutation.
 * Timing, queued frames, object-fit and text remain bound to each source. */
static int layout_command(AVFilterContext *ctx, const char *cmd, const char *arg,
                          char *res, int res_len, int flags)
{
    LibplaceboContext *s = ctx->priv;
    uint8_t order[LL_MAX_LAYERS];

    if (strcmp(cmd, "order"))
        return ff_filter_process_command(ctx, cmd, arg, res, res_len, flags);
    if (!arg || ll_parse_order(arg, strlen(arg), s->nb_inputs, order) < 0)
        return AVERROR(EINVAL);
    ff_mutex_lock(&s->order_lock);
    memcpy(s->order, order, s->nb_inputs);
    ff_mutex_unlock(&s->order_lock);
    return 0;
}

static const AVOption layout_options[] = {
    { "scene", "liblayout HTML or structured scene", OFFSET(layout_data), AV_OPT_TYPE_BINARY, .flags = STATIC },
    { "w", "Output width", OFFSET(w_expr), AV_OPT_TYPE_STRING, .flags = STATIC },
    { "h", "Output height", OFFSET(h_expr), AV_OPT_TYPE_STRING, .flags = STATIC },
    { "fps", "Output frame rate", OFFSET(fps_string), AV_OPT_TYPE_STRING, .flags = STATIC },
    OPTS_COMMON
    { NULL },
};

AVFILTER_DEFINE_CLASS(layout);
