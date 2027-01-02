/*
 * Copyright 2027 Roberto Leinardi.
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

/*
 * Preloaded into the demo while the promo video is recorded (rig.py), so that the application needs no
 * code for it: it scrolls the page smoothly, which a wheel event under Xvfb does not, and lists the
 * mapped widgets with their place, so that the pointer finds them by label. It reads commands, one a
 * line, from the FIFO of DIRECTOR_FIFO:
 *
 *   dump             write the widgets to DIRECTOR_OUT: type, x, y, width, height, text
 *   scroll Y MS      scroll the largest scrollable page to Y in MS milliseconds
 *   size W H         resize the window
 *   nodevel          drop the stripes of a development build
 *
 * Each toast that shows is appended to DIRECTOR_TOASTS: none is expected in a take.
 */

#include <fcntl.h>
#include <gtk/gtk.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#define POLL_MS 8

static int fifo = -1;
static GString *pending;
static GtkWidget *last_toast;

typedef struct {
    GtkAdjustment *adjustment;
    double from, to, duration;
    gint64 start;
} Scroll;

static gboolean scroll_tick(GtkWidget *widget, GdkFrameClock *clock, gpointer data) {
    (void)widget;
    Scroll *scroll = data;
    gint64 now = gdk_frame_clock_get_frame_time(clock);
    if (scroll->start == 0)
        scroll->start = now;
    double t = MIN(1, (now - scroll->start) / 1000.0 / scroll->duration);
    double eased = t < 0.5 ? 4 * t * t * t : 1 - pow(-2 * t + 2, 3) / 2;
    gtk_adjustment_set_value(scroll->adjustment, scroll->from + (scroll->to - scroll->from) * eased);
    return t < 1;
}

/* The widest mapped window: the application's, not a popover or a dialog of its own. */
static GtkWidget *main_window(void) {
    GListModel *windows = gtk_window_get_toplevels();
    GtkWidget *widest = NULL;
    for (guint i = 0; i < g_list_model_get_n_items(windows); i++) {
        GtkWidget *window = g_list_model_get_item(windows, i);
        if (gtk_widget_get_mapped(window) &&
            (widest == NULL || gtk_widget_get_width(window) > gtk_widget_get_width(widest)))
            widest = window;
        g_object_unref(window);
    }
    return widest;
}

static void find_page(GtkWidget *widget, GtkWidget **page, double *area) {
    if (!gtk_widget_get_mapped(widget))
        return;
    if (GTK_IS_SCROLLED_WINDOW(widget)) {
        GtkAdjustment *v = gtk_scrolled_window_get_vadjustment(GTK_SCROLLED_WINDOW(widget));
        double size = (double)gtk_widget_get_width(widget) * gtk_widget_get_height(widget);
        if (gtk_adjustment_get_upper(v) - gtk_adjustment_get_page_size(v) > 1 && size > *area) {
            *page = widget;
            *area = size;
        }
    }
    for (GtkWidget *c = gtk_widget_get_first_child(widget); c; c = gtk_widget_get_next_sibling(c))
        find_page(c, page, area);
}

static void list_widgets(GtkWidget *widget, GtkWidget *window, FILE *out) {
    graphene_rect_t at;
    if (!gtk_widget_get_mapped(widget))
        return;
    const char *text = GTK_IS_LABEL(widget) ? gtk_label_get_text(GTK_LABEL(widget))
                                            : gtk_widget_get_tooltip_text(widget);
    if ((text || GTK_IS_BUTTON(widget)) && gtk_widget_compute_bounds(widget, window, &at)) {
        char *line = g_strdelimit(g_strdup(text ? text : ""), "\n\t", ' ');
        fprintf(out, "%s\t%.0f\t%.0f\t%.0f\t%.0f\t%s\n", G_OBJECT_TYPE_NAME(widget), at.origin.x,
                at.origin.y, at.size.width, at.size.height, line);
        g_free(line);
    }
    for (GtkWidget *c = gtk_widget_get_first_child(widget); c; c = gtk_widget_get_next_sibling(c))
        list_widgets(c, window, out);
}

static const char *first_label(GtkWidget *widget) {
    if (GTK_IS_LABEL(widget))
        return gtk_label_get_text(GTK_LABEL(widget));
    for (GtkWidget *c = gtk_widget_get_first_child(widget); c; c = gtk_widget_get_next_sibling(c)) {
        const char *text = first_label(c);
        if (text)
            return text;
    }
    return NULL;
}

static GtkWidget *find_toast(GtkWidget *widget) {
    if (!gtk_widget_get_mapped(widget))
        return NULL;
    if (strcmp(G_OBJECT_TYPE_NAME(widget), "AdwToastWidget") == 0)
        return widget;
    for (GtkWidget *c = gtk_widget_get_first_child(widget); c; c = gtk_widget_get_next_sibling(c)) {
        GtkWidget *toast = find_toast(c);
        if (toast)
            return toast;
    }
    return NULL;
}

static void run(const char *command, GtkWidget *window) {
    double to, duration;
    int width, height;
    if (strcmp(command, "dump") == 0) {
        const char *path = g_getenv("DIRECTOR_OUT");
        char *partial = g_strconcat(path, ".partial", NULL);
        FILE *out = fopen(partial, "w");
        if (out) {
            list_widgets(window, window, out);
            fclose(out);
            rename(partial, path);
        }
        g_free(partial);
    } else if (sscanf(command, "scroll %lf %lf", &to, &duration) == 2) {
        GtkWidget *page = NULL;
        double area = 0;
        find_page(window, &page, &area);
        if (!page)
            return;
        Scroll *scroll = g_new0(Scroll, 1);
        GtkAdjustment *v = gtk_scrolled_window_get_vadjustment(GTK_SCROLLED_WINDOW(page));
        scroll->adjustment = v;
        scroll->from = gtk_adjustment_get_value(v);
        scroll->to = MIN(to, gtk_adjustment_get_upper(v) - gtk_adjustment_get_page_size(v));
        scroll->duration = duration;
        gtk_widget_add_tick_callback(page, scroll_tick, scroll, g_free);
    } else if (sscanf(command, "size %d %d", &width, &height) == 2) {
        gtk_window_set_default_size(GTK_WINDOW(window), width, height);
    } else if (strcmp(command, "nodevel") == 0) {
        gtk_widget_remove_css_class(window, "devel");
    }
}

static gboolean poll_fifo(gpointer data) {
    (void)data;
    char bytes[512], *end;
    ssize_t count;
    GtkWidget *window = main_window();
    if (!window)
        return G_SOURCE_CONTINUE;
    while ((count = read(fifo, bytes, sizeof bytes)) > 0)
        g_string_append_len(pending, bytes, count);
    while ((end = strchr(pending->str, '\n'))) {
        *end = '\0';
        run(pending->str, window);
        g_string_erase(pending, 0, strlen(pending->str) + 1);
    }
    return G_SOURCE_CONTINUE;
}

static gboolean watch_toasts(gpointer data) {
    (void)data;
    GtkWidget *window = main_window();
    GtkWidget *toast = window ? find_toast(window) : NULL;
    if (toast && toast != last_toast) {
        const char *text = first_label(toast);
        FILE *out = fopen(g_getenv("DIRECTOR_TOASTS"), "a");
        if (out) {
            fprintf(out, "%s\n", text ? text : "(a toast without a label)");
            fclose(out);
        }
    }
    last_toast = toast;
    return G_SOURCE_CONTINUE;
}

__attribute__((constructor)) static void start(void) {
    const char *path = g_getenv("DIRECTOR_FIFO");
    if (!path)
        return;
    fifo = open(path, O_RDWR | O_NONBLOCK);
    pending = g_string_new("");
    g_timeout_add(POLL_MS, poll_fifo, NULL);
    g_timeout_add(200, watch_toasts, NULL);
}
