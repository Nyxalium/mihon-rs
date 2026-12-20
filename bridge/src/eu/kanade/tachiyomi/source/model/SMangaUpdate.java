package eu.kanade.tachiyomi.source.model;

import java.util.List;
import kotlin.jvm.functions.Function1;
import kotlin.jvm.internal.DefaultConstructorMarker;

public class SMangaUpdate {
    public final Function1 manga;
    public final Function1 chapters;
    public final Function1 related;
    public SManga legacyManga;
    public List legacyChapters;

    public SMangaUpdate(Function1 manga, Function1 chapters, Function1 related) {
        this.manga = manga;
        this.chapters = chapters;
        this.related = related;
    }

    public SMangaUpdate(Function1 manga, Function1 chapters) {
        this(manga, chapters, null);
    }

    @SuppressWarnings("unchecked")
    public SMangaUpdate(final SManga manga, final List chapters, final List related) {
        this.manga = (Function1<Object, Object>) arg -> manga;
        this.chapters = (Function1<Object, Object>) arg -> chapters;
        this.related = related == null
                ? null
                : (Function1<Object, Object>) arg -> related;
        this.legacyManga = manga;
        this.legacyChapters = chapters;
    }

    public SMangaUpdate(SManga manga, List chapters, List related, int mask, DefaultConstructorMarker marker) {
        this(manga, chapters, (mask & 4) != 0 ? null : related);
    }

    @SuppressWarnings("unchecked")
    public SMangaUpdate(final SManga manga, final Function1 chapters, final Function1 related) {
        this((Function1<Object, Object>) arg -> manga, chapters, related);
        this.legacyManga = manga;
    }

    public SMangaUpdate(SManga manga, Function1 chapters, Function1 related, int mask, DefaultConstructorMarker marker) {
        this(manga, chapters, (mask & 4) != 0 ? null : related);
    }

    /** Legacy (extensions-lib <= 1.6) constructor descriptor: (SManga, List). */
    @SuppressWarnings("unchecked")
    public SMangaUpdate(final SManga manga, final List chapters) {
        this.manga = (Function1<Object, Object>) arg -> manga;
        this.chapters = (Function1<Object, Object>) arg -> chapters;
        this.related = null;
        this.legacyManga = manga;
        this.legacyChapters = chapters;
    }
}
