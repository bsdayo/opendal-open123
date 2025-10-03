# opendal-open123

[Apache OpenDAL™](https://opendal.apache.org) 对接 [123 云盘开放平台](https://www.123pan.com/developer) 的实现

## 功能

- [ ] create_dir
- [x] stat
- [ ] read
- [ ] write
- [ ] delete
- [ ] list
- [ ] copy
- [ ] rename
- [ ] presign

## 使用

_开发中，暂未发布到 crates.io_

```rust
use opendal::Operator;
use opendal::layers::LoggingLayer;
use opendal_open123::Open123Builder;

#[tokio::main]
async fn main() {
    let builder = Open123Builder::default()
        .client_id("your_client_id")
        .client_secret("your_client_secret");

    let op = Operator::new(builder)
        .unwrap()
        .layer(LoggingLayer::default())
        .finish();

    let stat = op.stat("test.txt").await.unwrap();
    println!("{:#?}", stat);
}
```

## 局限

截至当前（2025-10-04），123 云盘开放平台并没有提供根据文件路径获取文件 ID 的接口。
因此，本实现在每个文件操作前都需要从根目录开始，一级级执行列表操作，查找并获取到目标路径的文件 ID ，
最后使用文件 ID 调用实际的操作接口。

这可能会造成一些不必要的性能开销，或容易触发 QPS 限制。如果你有更好的解决方案，欢迎反馈！

## 参考

- [123 云盘开放平台开发文档](https://123yunpan.yuque.com/org-wiki-123yunpan-muaork/cr6ced)
- [apache/opendal](https://github.com/apache/opendal)

## 许可

[MIT](LICENSE)
