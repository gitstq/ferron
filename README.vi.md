# Ferron

**Một ngăn xếp hệ thống tương thích Windows, an toàn bộ nhớ, viết lại từ đầu bằng Rust.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · **Tiếng Việt** · [العربية](README.ar.md)

> Trạng thái: **pre-alpha / giai đoạn RFC.** Hiện chưa khởi động được. Giai đoạn RFC sinh ra chính là để như vậy.

**Đọc [MANIFESTO.md](MANIFESTO.md) trước** — đó là phần lập luận. Tệp này là sách hướng dẫn.

## Đây là gì

Một ngăn xếp hệ điều hành xây từ đầu:

1. **Rust từ dòng đầu tiên.** `unsafe` được coi là tài nguyên khan hiếm: liệt kê được, kiểm toán được, đếm được trong CI.
2. **Nói NT ABI.** Nạp được tệp nhị phân PE và hiện thực một tập con các lời gọi hệ thống NT.
3. **Nhân trước tiên.** Quản lý bộ nhớ, bộ lập lịch và mô hình đối tượng đứng trước mọi thứ có cửa sổ trên màn hình.

## Đây không phải là gì

| Không phải | Vì sao |
| --- | --- |
| Bản fork hay mod của Windows 11 | Windows là mã đóng: không sửa được, không phát hành lại được, không dịch ngược được. |
| Lớp chuyển đổi kiểu Wine | Chúng tôi làm chính cái nhân, không phải cái vỏ trên Linux. |
| Bản phân phối Linux gắn desktop Rust | Ranh giới syscall, bộ lập lịch và mô hình đối tượng đều là của chúng tôi. |
| Dự án cuối tuần | Việc ở quy mô mười năm. Nói rõ ngay từ đầu. |

## Ba thứ, không phải một

| | Cái gì | Vì sao tồn tại |
| --- | --- | --- |
| 1 | **Nhân** — NT ABI, Rust, nhân trước tiên | chính bản thân nó |
| 2 | **Bộ kiểm thử tương thích** — đặc tả hành vi NT dạng chạy được | biến "chúng tôi đang làm HĐH" thành một con số |
| 3 | **Sổ an toàn** — đếm `unsafe` công khai, CI bắt buộc | làm luận điểm cốt lõi có thể bị phản bác |

Bảng điểm là lý do dự án có thể tham gia được. Cùng một bộ đặc tả chạy trên Ferron, ReactOS, Wine hoặc một máy ảo Windows thật, và in ra một câu:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Lộ trình là lời hứa. Câu đó là bằng chứng. Chi tiết tại [docs/conformance.md](docs/conformance.md).

## Lộ trình

| M0 khởi tạo | M1 khởi động và bộ nhớ | M2 thực thi | M3 mô hình đối tượng | M4 I/O và lưu trữ | M5 ABI | M6 không gian người dùng | M7 hệ sinh thái |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, đặc tả | UEFI, phân trang, heap | lập lịch, đồng bộ, IRQL | handle, đếm tham chiếu, IPC | IRP, trình điều khiển, NVMe | bộ nạp PE, syscall | kernel32, cửa sổ | GPU, mạng, trình điều khiển |

Mỗi cột mốc kết thúc bằng **một bản demo quay được**. Không có demo thì không phải cột mốc. Chi tiết tại [ROADMAP.md](ROADMAP.md).

## Tham gia thế nào

- **Viết một đặc tả.** Cửa vào dễ nhất: chọn một hành vi NT đã được tài liệu hóa, viết ba mươi dòng. Không cần kinh nghiệm nhân.
- **Viết một RFC.** Hiện nay đóng góp giá trị nhất là lập luận, không phải mã.
- **Nhận một thành phần.** Bảng chủ sở hữu gần như trống, và dòng trống chính là nút thắt.
- **Dịch.** Ngôn ngữ nào cũng cần người bản ngữ soát.
- **Thử trên máy thật.** Từ M1 trở đi, báo cáo khởi động là dữ liệu chúng tôi không tự tạo ra được.

Đọc [CONTRIBUTING.md](CONTRIBUTING.md) trước PR đầu tiên. **Quy tắc clean-room** không phải là gợi ý.

## Pháp lý và clean room

Đây là hiện thực lại theo kiểu clean-room. Không tệp nhị phân dịch ngược, không mã nguồn rò rỉ, không mã WRK. Tài liệu công khai được phép dùng, nhưng phải ghi nguồn trong PR. Commit phải ký (`git commit -s`).

## Vì sao tên là Ferron

*ferron* là thợ rèn, từ tiếng Latinh *ferrum*, sắt. Cái tên chỉ người rèn sắt, không chỉ sắt.

## Giấy phép

MIT, xem [LICENSE](LICENSE).

---

*Bản dịch này có thể chậm hơn bản gốc tiếng Anh. Thấy lỗi thì gửi PR.*
