"""Position a borderless Tk panel on the monitor containing the tray icon."""
import ctypes
from ctypes import wintypes

user32 = ctypes.WinDLL('user32', use_last_error=True)


class MonitorInfo(ctypes.Structure):
    _fields_ = [('size', wintypes.DWORD), ('monitor', wintypes.RECT),
                ('work', wintypes.RECT), ('flags', wintypes.DWORD)]


user32.MonitorFromPoint.argtypes = (wintypes.POINT, wintypes.DWORD)
user32.MonitorFromPoint.restype = wintypes.HANDLE
user32.GetMonitorInfoW.argtypes = (wintypes.HANDLE, ctypes.POINTER(MonitorInfo))
user32.GetCursorPos.argtypes = (ctypes.POINTER(wintypes.POINT),)
user32.GetAncestor.argtypes = (wintypes.HWND, wintypes.UINT)
user32.GetAncestor.restype = wintypes.HWND
user32.SetForegroundWindow.argtypes = (wintypes.HWND,)


def cursor_position():
    point = wintypes.POINT()
    user32.GetCursorPos(ctypes.byref(point))
    return point.x, point.y


def work_area(point, root):
    monitor = user32.MonitorFromPoint(wintypes.POINT(*point), 2)  # nearest monitor
    info = MonitorInfo()
    info.size = ctypes.sizeof(info)
    if monitor and user32.GetMonitorInfoW(monitor, ctypes.byref(info)):
        r = info.work
        return r.left, r.top, r.right, r.bottom
    return 0, 0, root.winfo_screenwidth(), root.winfo_screenheight()


def placement(point, size, bounds):
    x, y = point
    w, h = size
    left, top, right, bottom = bounds
    pad = 6
    # Prefer the space above a bottom taskbar, flip below a top taskbar.
    x = x - w - pad if x + w + pad > right else x + pad
    y = y - h - pad if y - h - pad >= top else y + pad
    return (max(left + pad, min(x, right - w - pad)),
            max(top + pad, min(y, bottom - h - pad)))


def show_popup(root, point, size):
    x, y = placement(point, size, work_area(point, root))
    # Explicit + before signed coordinates keeps negative monitor origins absolute.
    root.geometry(f'{size[0]}x{size[1]}+{x}+{y}')
    root.deiconify()
    root.lift()
    root.update_idletasks()
    user32.SetForegroundWindow(user32.GetAncestor(root.winfo_id(), 2))
    root.focus_force()
