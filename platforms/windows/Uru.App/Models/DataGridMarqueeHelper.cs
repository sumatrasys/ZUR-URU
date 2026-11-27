using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shapes;

namespace UruApp.Models
{
    /// <summary>
    /// Enables Explorer-style left-click drag marquee (rubber-band) multi-selection on a WPF DataGrid
    /// without interfering with column header sorting/resizing, scrollbars, single clicks, or double-clicks.
    /// </summary>
    public sealed class DataGridMarqueeHelper
    {
        private readonly DataGrid _grid;
        private readonly Canvas _overlayCanvas;
        private readonly Rectangle _marqueeRect;

        private bool _isTracking;
        private bool _isDragging;
        private Point _startPoint;
        private bool _additiveCtrl;
        private readonly HashSet<object> _preDragSelection = new();

        private DataGridMarqueeHelper(DataGrid grid, Canvas overlayCanvas, Rectangle marqueeRect)
        {
            _grid = grid;
            _overlayCanvas = overlayCanvas;
            _marqueeRect = marqueeRect;

            _grid.PreviewMouseLeftButtonDown += OnPreviewMouseLeftButtonDown;
            _grid.PreviewMouseMove += OnPreviewMouseMove;
            _grid.PreviewMouseLeftButtonUp += OnPreviewMouseLeftButtonUp;
            _grid.LostMouseCapture += OnLostMouseCapture;
        }

        public static void Attach(DataGrid grid, Canvas overlayCanvas, Rectangle marqueeRect)
        {
            _ = new DataGridMarqueeHelper(grid, overlayCanvas, marqueeRect);
        }

        private void OnPreviewMouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.ClickCount > 1)
            {
                CancelDrag();
                return;
            }

            if (e.OriginalSource is not DependencyObject dep)
                return;

            if (FindAncestor<DataGridColumnHeader>(dep) != null ||
                FindAncestor<ScrollBar>(dep) != null ||
                FindAncestor<Thumb>(dep) != null ||
                FindAncestor<ButtonBase>(dep) != null)
            {
                return;
            }

            _startPoint = e.GetPosition(_grid);
            _additiveCtrl = (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control;
            _preDragSelection.Clear();
            if (_additiveCtrl)
            {
                foreach (var item in _grid.SelectedItems)
                    _preDragSelection.Add(item);
            }
            _isTracking = true;
            _isDragging = false;
        }

        private void OnPreviewMouseMove(object sender, MouseEventArgs e)
        {
            if (!_isTracking)
                return;

            if (e.LeftButton != MouseButtonState.Pressed)
            {
                FinishDrag(clearIfEmptyClick: false);
                return;
            }

            Point current = e.GetPosition(_grid);
            if (!_isDragging)
            {
                if (Math.Abs(current.X - _startPoint.X) < 5.0 &&
                    Math.Abs(current.Y - _startPoint.Y) < 5.0)
                {
                    return;
                }

                _isDragging = true;
                _grid.CaptureMouse();
                _marqueeRect.Visibility = Visibility.Visible;
            }

            AutoScrollIfNeeded(current);

            double x = Math.Max(0, Math.Min(_startPoint.X, current.X));
            double y = Math.Max(0, Math.Min(_startPoint.Y, current.Y));
            double right = Math.Min(_grid.ActualWidth, Math.Max(_startPoint.X, current.X));
            double bottom = Math.Min(_grid.ActualHeight, Math.Max(_startPoint.Y, current.Y));

            Canvas.SetLeft(_marqueeRect, x);
            Canvas.SetTop(_marqueeRect, y);
            _marqueeRect.Width = Math.Max(1.0, right - x);
            _marqueeRect.Height = Math.Max(1.0, bottom - y);

            ApplySelectionInRect(new Rect(x, y, Math.Max(1.0, right - x), Math.Max(1.0, bottom - y)));
            e.Handled = true;
        }

        private void OnPreviewMouseLeftButtonUp(object sender, MouseButtonEventArgs e)
        {
            if (!_isTracking)
                return;

            bool wasDragging = _isDragging;
            bool clickedEmptyArea = !wasDragging && e.OriginalSource is DependencyObject dep && FindAncestor<DataGridRow>(dep) == null;
            FinishDrag(clearIfEmptyClick: clickedEmptyArea);

            if (wasDragging)
                e.Handled = true;
        }

        private void OnLostMouseCapture(object sender, MouseEventArgs e)
        {
            if (_isDragging)
                FinishDrag(clearIfEmptyClick: false);
        }

        private void CancelDrag()
        {
            _isTracking = false;
            _isDragging = false;
            _marqueeRect.Visibility = Visibility.Collapsed;
            if (_grid.IsMouseCaptured)
                _grid.ReleaseMouseCapture();
        }

        private void FinishDrag(bool clearIfEmptyClick)
        {
            _isTracking = false;
            _isDragging = false;
            _marqueeRect.Visibility = Visibility.Collapsed;
            if (_grid.IsMouseCaptured)
                _grid.ReleaseMouseCapture();

            if (clearIfEmptyClick && !_additiveCtrl && (Keyboard.Modifiers & ModifierKeys.Shift) == 0)
            {
                _grid.SelectedItems.Clear();
            }
        }

        private void ApplySelectionInRect(Rect marquee)
        {
            var hitItems = new HashSet<object>(_additiveCtrl ? _preDragSelection : Array.Empty<object>());

            for (int i = 0; i < _grid.Items.Count; i++)
            {
                object item = _grid.Items[i];
                if (_grid.ItemContainerGenerator.ContainerFromIndex(i) is DataGridRow row)
                {
                    try
                    {
                        Rect rowBounds = row.TransformToAncestor(_grid)
                            .TransformBounds(new Rect(0, 0, row.ActualWidth, row.ActualHeight));
                        if (rowBounds.IntersectsWith(marquee))
                        {
                            hitItems.Add(item);
                        }
                    }
                    catch
                    {
                        // Ignore unmeasured containers
                    }
                }
            }

            for (int i = _grid.SelectedItems.Count - 1; i >= 0; i--)
            {
                var cur = _grid.SelectedItems[i];
                if (!hitItems.Contains(cur))
                    _grid.SelectedItems.Remove(cur);
            }
            foreach (var item in hitItems)
            {
                if (!_grid.SelectedItems.Contains(item))
                    _grid.SelectedItems.Add(item);
            }
        }

        private void AutoScrollIfNeeded(Point current)
        {
            var sv = FindDescendant<ScrollViewer>(_grid);
            if (sv == null)
                return;

            const double edgeMargin = 28.0;
            const double step = 12.0;
            if (current.Y > _grid.ActualHeight - 8.0)
                sv.ScrollToVerticalOffset(Math.Min(sv.ScrollableHeight, sv.VerticalOffset + step));
            else if (current.Y < edgeMargin && sv.VerticalOffset > 0)
                sv.ScrollToVerticalOffset(Math.Max(0, sv.VerticalOffset - step));
        }

        private static T? FindAncestor<T>(DependencyObject current) where T : DependencyObject
        {
            while (current != null)
            {
                if (current is T match)
                    return match;
                current = VisualTreeHelper.GetParent(current);
            }
            return null;
        }

        private static T? FindDescendant<T>(DependencyObject root) where T : DependencyObject
        {
            int count = VisualTreeHelper.GetChildrenCount(root);
            for (int i = 0; i < count; i++)
            {
                var child = VisualTreeHelper.GetChild(root, i);
                if (child is T match)
                    return match;
                var nested = FindDescendant<T>(child);
                if (nested != null)
                    return nested;
            }
            return null;
        }
    }
}
