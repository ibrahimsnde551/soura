package com.soura.app;

import android.app.Activity;
import android.graphics.Color;
import android.graphics.Typeface;
import android.os.Bundle;
import android.view.Gravity;
import android.view.ViewGroup;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

public class MainActivity extends Activity {

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        int pad = dp(16);

        ScrollView scroll = new ScrollView(this);
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        list.setPadding(pad, pad, pad, pad);
        list.setLayoutDirection(LinearLayout.LAYOUT_DIRECTION_RTL);

        TextView title = new TextView(this);
        title.setText("سورة");
        title.setTextSize(28);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setGravity(Gravity.CENTER);
        title.setPadding(0, 0, 0, dp(4));
        list.addView(title);

        TextView subtitle = new TextView(this);
        subtitle.setText(SouraCore.surahCount() + " سورة · " + SouraCore.totalAyahs() + " آية");
        subtitle.setTextSize(14);
        subtitle.setTextColor(Color.DKGRAY);
        subtitle.setGravity(Gravity.CENTER);
        subtitle.setPadding(0, 0, 0, pad);
        list.addView(subtitle);

        int count = SouraCore.surahCount();
        for (int i = 0; i < count; i++) {
            TextView row = new TextView(this);
            row.setText((i + 1) + ". " + SouraCore.surahName(i) + " — " + SouraCore.surahAyahs(i) + " آية");
            row.setTextSize(18);
            row.setPadding(dp(8), dp(10), dp(8), dp(10));
            list.addView(row);
        }

        scroll.addView(list, new ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        setContentView(scroll);
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }
}
