package com.ingun.antivirus;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.view.animation.LinearInterpolator;
import android.widget.FrameLayout;

/** The ring around the logo that says how the phone is. While something is checked, a part of it goes around. */
final class Ring extends FrameLayout {
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final int color;
    private final boolean busy;
    private final float width;
    private final ValueAnimator turn = ValueAnimator.ofFloat(0, 360);

    Ring(Context context, int color, boolean busy, float width) {
        super(context);
        this.color = color;
        this.busy = busy;
        this.width = width;
        setWillNotDraw(false);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeCap(Paint.Cap.ROUND);
        turn.setDuration(1400);
        turn.setRepeatCount(ValueAnimator.INFINITE);
        turn.setInterpolator(new LinearInterpolator());
        turn.addUpdateListener(a -> invalidate());
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        if (busy) turn.start();
    }

    @Override
    protected void onDetachedFromWindow() {
        turn.cancel();
        super.onDetachedFromWindow();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float middle = getWidth() / 2f;
        // A soft light, and a thin line between it and the ring.
        paint.setStyle(Paint.Style.FILL);
        paint.setColor(color & 0xffffff | 0x1a000000);
        canvas.drawCircle(middle, middle, middle, paint);
        paint.setColor(0x14ffffff);
        canvas.drawCircle(middle, middle, middle - width * 3.4f, paint);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeWidth(width);
        float edge = width * 2.4f;
        paint.setColor(busy ? 0x33ffffff : color);
        canvas.drawCircle(middle, middle, middle - edge, paint);
        if (!busy) return;
        paint.setColor(color);
        canvas.drawArc(edge, edge, getWidth() - edge, getWidth() - edge, (float) turn.getAnimatedValue() - 90, 100, false, paint);
    }
}
