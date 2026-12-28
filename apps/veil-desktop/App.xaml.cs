using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media.Animation;

namespace Veil;

public partial class App : Application
{
    private void Hover(object sender, MouseEventArgs e)
    {
        var button = (Button)sender;
        var previous = button.Opacity;
        var target = button.IsMouseOver ? .84 : 1;
        button.Opacity = target;
        if (SystemParameters.ClientAreaAnimation)
            button.BeginAnimation(UIElement.OpacityProperty, new DoubleAnimation(previous, target, TimeSpan.FromMilliseconds(120))
            {
                EasingFunction = new QuadraticEase { EasingMode = EasingMode.EaseOut },
                FillBehavior = FillBehavior.Stop
            });
    }
}
