// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Windows only: the system's right-click menu and the icon in the tray.

use eframe::egui;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows::core::{Interface, HSTRING, PCSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{DefSubclassProc, IContextMenu, IContextMenu2, IShellFolder, RemoveWindowSubclass, SHBindToParent, SHParseDisplayName, SetWindowSubclass, CMF_NORMAL, CMINVOKECOMMANDINFO};
use windows::Win32::UI::WindowsAndMessaging::{CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow, ShowWindow, TrackPopupMenuEx, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_CLOSE, WM_DRAWITEM, WM_INITMENUPOPUP, WM_MEASUREITEM};

/// The window's handle, as a number so that it can travel between closures.
#[derive(Clone, Copy)]
pub struct Window(pub isize);

impl Window {
    fn handle(self) -> HWND {
        HWND(self.0 as *mut _)
    }

    pub fn hide(self) {
        // SAFETY: a handle of our own window
        unsafe {
            let _ = ShowWindow(self.handle(), SW_HIDE);
        }
    }

    fn show(self) {
        // SAFETY: a handle of our own window
        unsafe {
            let _ = ShowWindow(self.handle(), SW_SHOW);
            let _ = ShowWindow(self.handle(), SW_RESTORE);
            let _ = SetForegroundWindow(self.handle());
        }
    }
}

thread_local! {
    /// the menu on screen, for the submenus it fills only when they open ("Send to", "Open with")
    static OPEN_MENU: RefCell<Option<IContextMenu2>> = const { RefCell::new(None) };
}

unsafe extern "system" fn forward(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    if matches!(message, WM_INITMENUPOPUP | WM_DRAWITEM | WM_MEASUREITEM) {
        let menu = OPEN_MENU.with(|m| m.borrow().clone());
        if let Some(menu) = menu {
            // SAFETY: the messages are passed on as they came
            if unsafe { menu.HandleMenuMsg(message, w, l) }.is_ok() {
                return LRESULT(0);
            }
        }
    }
    // SAFETY: the arguments of this very message
    unsafe { DefSubclassProc(window, message, w, l) }
}

/// Shows Explorer's menu for `paths` at the pointer and runs what is picked. Items outside the
/// first one's folder are left out: a shell menu belongs to one folder.
pub fn shell_menu(window: Window, paths: &[PathBuf]) -> windows::core::Result<()> {
    let Some(parent) = paths.first().and_then(|p| p.parent()) else { return Ok(()) };
    let mut full: Vec<*mut ITEMIDLIST> = Vec::new();
    let result = (|| {
        for path in paths.iter().filter(|p| p.parent() == Some(parent)) {
            let name = HSTRING::from(path.as_os_str());
            let mut pidl = std::ptr::null_mut();
            // SAFETY: `name` lives through the call; the list is freed below
            unsafe { SHParseDisplayName(&name, None, &mut pidl, 0, None)? };
            full.push(pidl);
        }
        let mut folder: Option<IShellFolder> = None;
        let mut children: Vec<*const ITEMIDLIST> = Vec::new();
        for &pidl in &full {
            let mut child = std::ptr::null_mut();
            // SAFETY: `child` points into `pidl`, which outlives its use
            let owner: IShellFolder = unsafe { SHBindToParent(pidl, Some(&mut child))? };
            folder.get_or_insert(owner);
            children.push(child);
        }
        let Some(folder) = folder else { return Ok(()) };
        // SAFETY: COM calls on the UI thread, which winit has initialised for OLE
        unsafe {
            let context: IContextMenu = folder.GetUIObjectOf(window.handle(), &children, None)?;
            let menu = CreatePopupMenu()?;
            let shown = (|| {
                context.QueryContextMenu(menu, 0, 1, 0x7fff, CMF_NORMAL).ok()?;
                OPEN_MENU.with(|m| *m.borrow_mut() = context.cast().ok());
                let _ = SetWindowSubclass(window.handle(), Some(forward), 1, 0);
                let mut at = POINT::default();
                GetCursorPos(&mut at)?;
                let picked = TrackPopupMenuEx(menu, (TPM_RETURNCMD | TPM_RIGHTBUTTON).0, at.x, at.y, window.handle(), None).0;
                if picked > 0 {
                    let call = CMINVOKECOMMANDINFO {
                        cbSize: std::mem::size_of::<CMINVOKECOMMANDINFO>() as u32,
                        hwnd: window.handle(),
                        // a number in place of a name: the position in the menu
                        lpVerb: PCSTR((picked - 1) as usize as *const u8),
                        nShow: SW_SHOWNORMAL.0,
                        ..Default::default()
                    };
                    context.InvokeCommand(&call)?;
                }
                Ok(())
            })();
            let _ = RemoveWindowSubclass(window.handle(), Some(forward), 1);
            OPEN_MENU.with(|m| *m.borrow_mut() = None);
            let _ = DestroyMenu(menu);
            shown
        }
    })();
    for pidl in full {
        // SAFETY: allocated by SHParseDisplayName
        unsafe { CoTaskMemFree(Some(pidl as *const _)) };
    }
    result
}

pub struct Tray {
    _icon: TrayIcon,
}

/// The tray icon: a click brings the window back, its menu can also quit. The handlers act on the
/// window directly, because a hidden window is not drawn and would not see a message of ours.
pub fn tray(window: Window, quit: Arc<AtomicBool>, ctx: egui::Context, open: &str, exit: &str) -> Result<Tray, String> {
    let menu = Menu::new();
    let show = MenuItem::new(open, true, None);
    let leave = MenuItem::new(exit, true, None);
    menu.append_items(&[&show, &leave]).map_err(|e| e.to_string())?;
    let image = Icon::from_rgba(crate::icons::logo_rgba(32), 32, 32).map_err(|e| e.to_string())?;
    let icon = TrayIconBuilder::new().with_tooltip("Racko").with_icon(image).with_menu(Box::new(menu)).with_menu_on_left_click(false).build().map_err(|e| e.to_string())?;
    let redraw = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(event, TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }) {
            window.show();
            redraw.request_repaint();
        }
    }));
    let (show, leave) = (show.id().clone(), leave.id().clone());
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if *event.id() == show {
            window.show();
        } else if *event.id() == leave {
            quit.store(true, Ordering::Relaxed);
            window.show();
            // SAFETY: asks our own window to close
            unsafe {
                let _ = PostMessageW(Some(window.handle()), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        ctx.request_repaint();
    })));
    Ok(Tray { _icon: icon })
}
