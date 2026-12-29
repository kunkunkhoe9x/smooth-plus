# Changes

## 1.0.32 - Smooth Plus (Personal Build)

### English

- Fix Alt+Tab activation for Windows 11 File Explorer and windows behind partial overlays: harden `wins::activate`/`front` with visible/enabled popup checks, synchronous restore for responsive minimized windows, `AttachThreadInput` + `BringWindowToTop`, and `SwitchToThisWindow` fallback; send `mask_key()` before posting `Key::SwitchDone`; keep the current foreground window at index 0 of the switcher list
- Add a clear **Smooth Plus settings** gear button to the taskbar system buttons (with migration for existing configs), a **Taskbar layout** shortcut in the Start footer, and a tooltip on Quick Settings' gear button
- Allow dragging the Settings window anywhere on screen (including across monitors) via its non-interactive chrome/header, with a subtle top drag handle pill and zero-repaint `topic::MOVE` updates
- Keep the Settings window open in its own persistent layer across Alt+Tab, focus loss, clicking outside, and `Esc` — closing only when clicking its `×` button

### Vietnamese

- Sửa lỗi Alt+Tab không mở được Folder Explorer trên Windows 11 hoặc các cửa sổ phía sau cửa sổ mở một phần: tăng cường `wins::activate`/`front` (kiểm tra popup hiển thị và khả dụng, khôi phục đồng bộ khi cửa sổ thu nhỏ, `AttachThreadInput` + `BringWindowToTop`, fallback `SwitchToThisWindow`), gửi `mask_key()` trước `Key::SwitchDone`, và đưa cửa sổ đang active về đầu danh sách Alt+Tab
- Thêm nút **Cài đặt Smooth Plus** rõ ràng ngay trên thanh taskbar (tự bổ sung vào cấu hình cũ), thêm nút **Bố cục Taskbar** ở chân menu Start và thêm tooltip ở nút bánh răng trong Quick Settings
- Cho phép dùng chuột kéo di chuyển cửa sổ Cài đặt tới mọi vị trí (kể cả qua màn hình khác) từ phần nền/thanh tiêu đề trống, có thanh nắm kéo nhẹ ở trên và cập nhật vị trí mượt không vẽ lại
- Giữ cửa sổ Cài đặt luôn mở ở lớp riêng khi Alt+Tab, mất focus, bấm ra ngoài hoặc nhấn `Esc` — chỉ đóng khi nhấn nút `×`

## 1.0.31 - Smooth Plus (Personal Build)

### English

- Fork to `kunkunkhoe9x/smooth-plus` and point the built-in updater to this repository

### Vietnamese

- Fork sang `kunkunkhoe9x/smooth-plus` và chuyển trình cập nhật tích hợp sang kho mã nguồn này

## 1.0.30 - Smooth Plus by Zn1ght

### English

- Restore the small notification dot instead of the numeric badge

### Vietnamese

- Khôi phục chấm nhỏ báo có thông báo, bỏ huy hiệu số

## 1.0.29 - Smooth Plus by Zn1ght

### English

- Show a red count badge on the notification bell, capped at 99+

### Vietnamese

- Hiện huy hiệu đỏ có số trên chuông thông báo, tối đa 99+

## 1.0.28 - Smooth Plus by Zn1ght

### English

- Put Clear everything above notifications and consistently show the newest notification first
- Prevent a queued Windows notification snapshot from restoring notifications just cleared or dismissed
- Separate the panels: the bell and Win+N open notifications only; the clock opens the calendar only

### Vietnamese

- Đưa nút xóa toàn bộ lên trên và luôn xếp thông báo mới nhất ở đầu
- Chặn danh sách Windows đang chờ cập nhật làm hiện lại thông báo vừa xóa hoặc vừa bỏ qua
- Tách hai bảng: chuông và Win+N chỉ mở thông báo; đồng hồ chỉ mở lịch

## 1.0.27 - Smooth Plus by Zn1ght

### English

- Respect the selected auto-hide mode for full-screen apps: Never keeps the bar visible; When in the way and Always still hide as configured. Playing full-screen videos may still step aside

### Vietnamese

- Tôn trọng chế độ tự ẩn với app toàn màn hình: Never giữ thanh hiển thị; When in the way và Always vẫn ẩn theo thiết lập. Video đang phát toàn màn hình vẫn có thể nhường thanh

## 1.0.26 - Smooth Plus by Zn1ght

### English

- Let Start's app list grow to 80% of the monitor height so more apps are visible at once, while keeping the dock clear and leaving short lists compact
- Keep the existing search-results layout when typing

### Vietnamese

- Cho menu Start cao tối đa 80% màn hình để hiện nhiều app hơn, vẫn chừa chỗ cho dock và giữ menu gọn khi danh sách app ngắn
- Giữ nguyên bố cục kết quả tìm kiếm khi gõ

## 1.0.25 - Smooth Plus by Zn1ght

### English

- Animate each status button and pinned tray icon on its own compositor layer, so hovering over the clock, language, volume and other controls moves them smoothly instead of jumping
- Keep button hit areas fixed during the hover animation and respect Windows' reduced-motion setting

### Vietnamese

- Chuyển từng nút trạng thái và icon ghim trên tray sang lớp chuyển động riêng, giúp đồng hồ, ngôn ngữ, âm lượng và các nút khác nhích lên mượt khi rê chuột, không còn nhảy cóc
- Giữ nguyên vùng bấm khi nút chuyển động và tắt hiệu ứng nhích lên khi Windows tắt animation

## 1.0.24 - Smooth Plus by Zn1ght

### English

- Keep cached window previews visible when Chrome or another minimized app supplies only an icon to DWM, instead of letting that icon cover the saved picture
- Capture newly discovered and restored windows immediately so their previews are ready sooner

### Vietnamese

- Giữ ảnh xem trước đã lưu khi Chrome hoặc app thu nhỏ chỉ trả về icon qua DWM, không để icon che mất ảnh cửa sổ
- Chụp ảnh ngay khi phát hiện cửa sổ mới hoặc vừa khôi phục để có ảnh xem trước sớm hơn

## 1.0.23 - Smooth Plus by Zn1ght

### English

- Capture preview snapshots while windows are visible and at the moment they minimize, and keep them across restarts, so minimized apps such as Chrome still show their latest content

### Vietnamese

- Chụp ảnh xem trước khi cửa sổ đang hiển thị và ngay lúc thu nhỏ, đồng thời lưu lại giữa các lần mở để app thu nhỏ như Chrome vẫn hiện nội dung gần nhất

## 1.0.22 - Smooth Plus by Zn1ght

### English

- Keep a recent picture of visible windows so previews of minimized apps (Chrome and others) still show their content instead of just the app icon

### Vietnamese

- Lưu ảnh gần nhất của cửa sổ khi đang hiển thị để bản xem trước của app đang thu nhỏ (Chrome và các app khác) vẫn hiện nội dung thay vì chỉ có icon app

## 1.0.21 - Smooth Plus by Zn1ght

### English

- Show live window previews for minimized windows too, and retry a window picture that is not ready yet instead of leaving the preview empty

### Vietnamese

- Hiện ảnh xem trước cho cả cửa sổ đang thu nhỏ, và thử lại nếu ảnh cửa sổ chưa sẵn sàng thay vì để bản xem trước trống

## 1.0.20 - Smooth Plus by Zn1ght

### English

- Apply the clock seconds default to existing settings files after updating too (it can still be switched off under Settings → System tray → Show seconds)

### Vietnamese

- Áp dụng mặc định hiện giây trên đồng hồ cho cả file cấu hình cũ sau khi cập nhật (vẫn tắt được trong Cài đặt → System tray → Hiện giây)

## 1.0.19 - Smooth Plus by Zn1ght

### English

- Show seconds on the dock clock by default (toggle under Settings → System tray → Show seconds)

### Vietnamese

- Mặc định hiện giây trên đồng hồ ở dock (bật/tắt trong Cài đặt → System tray → Hiện giây)

## 1.0.18 - Smooth Plus by Zn1ght

### English

- Bring an app's window forward when files are dragged onto its button on the dock, and open files dropped there with that app

### Vietnamese

- Đưa cửa sổ app lên trước khi kéo tệp vào nút của app trên dock, và mở tệp thả thẳng vào đó bằng app ấy

## 1.0.17 - Smooth Plus by Zn1ght

### English

- Keep the window previews in fixed places while pointing across them instead of reordering them after every switch

### Vietnamese

- Giữ các ảnh xem trước cửa sổ cố định một chỗ khi rê chuột qua lại, không xếp lại thứ tự sau mỗi lần chuyển

## 1.0.16 - Smooth Plus by Zn1ght

### English

- Switch to a window when the pointer lands on its preview, so moving across the previews switches between an app's windows

### Vietnamese

- Rê chuột vào ảnh xem trước của cửa sổ nào là chuyển ngay sang cửa sổ đó, di chuột qua các ảnh là chuyển qua lại giữa các cửa sổ của app

## 1.0.15 - Smooth Plus by Zn1ght

### English

- Stop the whole status box from sinking when one of its buttons is pressed

### Vietnamese

- Không còn lún cả cụm trạng thái khi bấm vào một nút bên trong

## 1.0.14 - Smooth Plus by Zn1ght

### English

- Nudge only the pointed-at button in the status box instead of lifting the whole cluster

### Vietnamese

- Chỉ nâng icon đang trỏ trong cụm trạng thái thay vì nâng cả cụm

## 1.0.13 - Smooth Plus by Zn1ght

### English

- Add a switch in Taskbar settings to show or hide the search box next to Start
- Start the Start menu at the left edge of the dock instead of centering it on the Start button

### Vietnamese

- Thêm nút bật/tắt ô tìm kiếm cạnh Start trong Cài đặt Taskbar
- Mở menu Start bắt đầu từ mép trái của dock thay vì căn giữa vào nút Start

## 1.0.12 - Smooth Plus by Zn1ght

### English

- Retract the revealed dock when the pointer moves into another window near the bottom edge, such as Zalo's message box, so it no longer covers text fields while typing

### Vietnamese

- Tự ẩn lại dock khi con trỏ rời dock vào cửa sổ khác ở gần mép dưới, như ô soạn tin nhắn của Zalo, để dock không còn che ô gõ văn bản khi đang nhập

## 1.0.11 - Smooth Plus by Zn1ght

### English

- Fall back to Windows Snipping Tool when Zalo is not running for the screenshot button

### Vietnamese

- Fall back to Windows Snipping Tool when Zalo is not running for the screenshot button

## 1.0.10 - Smooth Plus by Zn1ght

### English

- Make the divided dark dock, hidden Home, hidden widgets and auto-hide the defaults

### Vietnamese

- Make the divided dark dock, hidden Home, hidden widgets and auto-hide the defaults

## 1.0.9 - Smooth Plus by Zn1ght

### English

- Add a screenshot button right of the notification bell that presses Caps Lock Ctrl Alt S

### Vietnamese

- Add a screenshot button right of the notification bell that presses Caps Lock Ctrl Alt S

## 1.0.8 - Smooth Plus by Zn1ght

### English

- Let every dock and hidden-panel icon be dragged between the status box and the hidden icons

### Vietnamese

- Let every dock and hidden-panel icon be dragged between the status box and the hidden icons

## 1.0.7 - Smooth Plus by Zn1ght

### English

- Center bar search results over the dock and show alerts at the right edge

### Vietnamese

- Center bar search results over the dock and show alerts at the right edge

## 1.0.6 - Smooth Plus by Zn1ght

### English

- Show bar search suggestions while the input method is still composing

### Vietnamese

- Show bar search suggestions while the input method is still composing

## 1.0.5 - Smooth Plus by Zn1ght

### English

- Type directly into the bar search box and shorten it by 30 percent

### Vietnamese

- Type directly into the bar search box and shorten it by 30 percent

## 1.0.4 - Smooth Plus by Zn1ght

### English

- Add a search box to the right of Start on the bar

### Vietnamese

- Add a search box to the right of Start on the bar

## 1.0.3 - Smooth Plus by Zn1ght

### English

- Keep 3 most recently installed and 3 most recently opened apps in the first row of All apps

### Vietnamese

- Keep 3 most recently installed and 3 most recently opened apps in the first row of All apps

## 1.0.2 - Smooth Plus by Zn1ght

### English

- Moved the repository to [github.com/Z-n1ght/smooth-plus](https://github.com/Z-n1ght/smooth-plus) and updated the in-app updater to follow the new owner.

### Tiếng Việt

- Chuyển kho mã nguồn sang [github.com/Z-n1ght/smooth-plus](https://github.com/Z-n1ght/smooth-plus) và cập nhật trình cập nhật trong app theo chủ tài khoản mới.

## 1.0.1 - Smooth Plus by Zn1ght

### English

- Rebranded as **Smooth Plus by Zn1ght**; the program, its files and its folder are named Smooth Plus.
- Merged the status box and the hidden-icons button into one dock island, with a Home button at the end and a Task Manager button beside it.
- The hidden-icons panel now holds the network button too; the three-dot button in Quick settings collapses Quick settings.
- Added the Vietnamese lunar calendar to the calendar panel (lunar day under each solar day, `1/11` on the first day, `N` for a leap month).
- Typing with the Windows Vietnamese Telex IME works in search: inline composition with live app suggestions.
- Hold and drag the volume button on the dock: left is quieter, right is louder.
- New update button in Quick settings; updates can come from GitHub releases of this repository or from an update server of your own (HTTPS manifest JSON with SHA-256).
- Auto-hide dock: it comes out when the pointer touches the bottom edge over a movie or a maximised window, and stays out of the way of full-screen games.
- Fixed Windows shortcuts (Ctrl+Esc for Start, Win+Ctrl+V for the sound page) and made sure Win released after another modifier does not open Start.

### Tiếng Việt

- Đổi thương hiệu thành **Smooth Plus by Zn1ght**; tên chương trình, tên tệp và thư mục đều là Smooth Plus.
- Gộp hộp trạng thái và nút icon ẩn thành một dock duy nhất, nút Home ở cuối và nút Task Manager ngay bên cạnh.
- Bảng icon ẩn có thêm nút mạng; nút ba chấm trong Quick settings dùng để thu nhỏ Quick settings.
- Thêm lịch âm Việt Nam vào bảng lịch (ngày âm dưới ngày dương, mùng 1 hiện `1/11`, tháng nhuận có `N`).
- Gõ tiếng Việt bằng Telex (IME) trong ô tìm kiếm đã hoạt động: hiện chữ đang gõ và gợi ý app ngay.
- Giữ và kéo nút âm lượng trên dock: kéo trái nhỏ hơn, kéo phải to hơn.
- Thêm nút cập nhật trong Quick settings; cập nhật lấy từ GitHub releases của kho này hoặc từ máy chủ riêng (manifest JSON qua HTTPS kèm SHA-256).
- Dock tự ẩn: trồi lên khi con trỏ chạm mép dưới lúc xem phim hoặc khi cửa sổ maximize, và nhường mép cho game full-screen.
- Sửa phím tắt Windows (Ctrl+Esc mở Start, Win+Ctrl+V mở trang âm thanh) và không còn mở nhầm Start khi nhả phím Win sau phím khác.

## 1.0.0 — Smooth Plus

### English

- Rebranded the modified project as **Smooth Plus** and moved the release version to `1.0.0`.
- Documented the upstream source at [fursonek/smooth](https://github.com/fursonek/smooth).

### Tiếng Việt

- Đổi thương hiệu bản mod thành **Smooth Plus** và chuyển phiên bản sang `1.0.0`.
- Ghi rõ nguồn upstream là [fursonek/smooth](https://github.com/fursonek/smooth).

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

## 0.5.1

### Taskbar

- Right-click CPU or Disk and choose **Taskbar layout** to align the bar to the left, centre or right.
  By default the whole row is centred, including the clock and tray. You can centre Start and your apps, or pin the tray to the right.
  Use **Balance sides** to place the app group between widgets while keeping the other tiles in order.
- Drag a tile along the bar, use **Move left** or **Move right** in its menu, or move the rows in Settings.
  Press Esc to cancel a drag. Hiding a widget and showing it again keeps its place.
- Adjust the gap between tiles, use compact readings for CPU, RAM and Disk, or lock the layout against accidental drags.
- Open hidden icons from the arrow, drag icons to pin them, switch keyboards and open the calendar and notifications from the clock.
  Choose the controls to show under **Settings → System tray**.

### Language and installation

- Choose **Tiếng Việt** in **Settings → General → Language**. Search understands Vietnamese with or without accents.
- Install or upgrade Smooth Plus with the Windows Installer package for Windows 11 x64. Quit Smooth Plus before running the MSI.

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
