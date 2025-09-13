use wasm_bindgen::prelude::*;
use web_sys::{
    console, HtmlCanvasElement, HtmlVideoElement, CanvasRenderingContext2d,
    ImageData, Blob, File
};
use js_sys::Uint8Array;

// 当 `wee_alloc` 特性被启用时，使用 `wee_alloc` 作为全局分配器
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// 性能优化的辅助函数
#[inline]
fn log_performance(message: &str) {
    #[cfg(not(feature = "debug"))]
    {
        // 在release模式下减少日志输出
        if message.contains("成功") || message.contains("失败") {
            console::log_1(&message.into());
        }
    }
    #[cfg(feature = "debug")]
    {
        console::log_1(&message.into());
    }
}


// 设置 panic hook，以便在控制台中显示 panic 消息
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    console::log_1(&"WASM 视频转图片模块已加载".into());
}

// 导出一个简单的测试函数
#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! 你已成功调用 WASM 函数", name)
}

// 创建视频元素并加载视频文件
#[wasm_bindgen]
pub async fn create_video_element_from_file(file: &File) -> Result<HtmlVideoElement, JsValue> {
    console::log_1(&format!("创建视频元素并加载视频文件").into());
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    
    // 创建video元素
    let video = document
        .create_element("video")?
        .dyn_into::<HtmlVideoElement>()?;
    
    // 设置视频属性
    video.set_cross_origin(Some("anonymous"));
    video.set_muted(true);
    video.set_preload("auto");
    
    // 创建对象URL
    let url = web_sys::Url::create_object_url_with_blob(&file)?;
    console::log_1(&format!("创建对象URL: {}", url).into());
    video.set_src(&url);
    console::log_1(&"设置视频源完成".into());
    
    // 等待视频加载完成，添加超时机制
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let video_clone = video.clone();
        let resolve_clone = resolve.clone();
        let reject_clone = reject.clone();
        
        // 设置超时
        let timeout_handler = Closure::wrap(Box::new(move || {
            console::log_1(&"视频加载超时".into());
            let error = js_sys::Error::new("视频加载超时");
            reject_clone.call1(&JsValue::UNDEFINED, &error).unwrap();
        }) as Box<dyn FnMut()>);
        
        let timeout_id = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                timeout_handler.as_ref().unchecked_ref(),
                10000 // 10秒超时
            ).unwrap();
        
        let load_handler = Closure::wrap(Box::new(move || {
            console::log_1(&"视频数据加载完成".into());
            // 清除超时
            web_sys::window().unwrap().clear_timeout_with_handle(timeout_id);
            resolve_clone.call0(&JsValue::UNDEFINED).unwrap();
        }) as Box<dyn FnMut()>);
        
        // 使用 loadeddata 事件而不是 load 事件
        video_clone.set_onloadeddata(Some(load_handler.as_ref().unchecked_ref()));
        load_handler.forget();
        timeout_handler.forget();
    });
    
    wasm_bindgen_futures::JsFuture::from(promise).await?;
    
    Ok(video)
}

// 从视频元素提取第一帧
#[wasm_bindgen]
pub async fn extract_first_frame_from_video(video: &HtmlVideoElement) -> Result<Vec<u8>, JsValue> {
    console::log_1(&"开始提取视频第一帧".into());
    
    // 创建canvas元素
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()?;
    
    // 设置canvas尺寸为视频尺寸
    canvas.set_width(video.video_width());
    canvas.set_height(video.video_height());
    
    console::log_1(&format!("Canvas尺寸: {}x{}", canvas.width(), canvas.height()).into());
    
    // 获取2D渲染上下文
    let context = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()?;
    
    // 将视频第一帧绘制到canvas上
    let _ = context.draw_image_with_html_video_element(video, 0.0, 0.0);
    console::log_1(&"视频帧已绘制到Canvas".into());
    
    // 将canvas转换为PNG数据
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let canvas_clone = canvas.clone();
        let resolve_clone = resolve.clone();
        let reject_clone = reject.clone();
        
        let callback = Closure::wrap(Box::new(move |blob: web_sys::Blob| {
            console::log_1(&"Canvas转换为Blob完成".into());
            resolve_clone.call1(&JsValue::UNDEFINED, &blob).unwrap();
        }) as Box<dyn FnMut(web_sys::Blob)>);
        
        let error_callback = Closure::wrap(Box::new(move |error: JsValue| {
            console::log_1(&format!("Canvas转换失败: {:?}", error).into());
            reject_clone.call1(&JsValue::UNDEFINED, &error).unwrap();
        }) as Box<dyn FnMut(JsValue)>);
        
        canvas_clone.to_blob_with_type(
            callback.as_ref().unchecked_ref(),
            "image/png"
        ).unwrap();
        
        callback.forget();
        error_callback.forget();
    });
    
    let blob = wasm_bindgen_futures::JsFuture::from(promise).await?
        .dyn_into::<Blob>()?;
    
    // 将blob转换为字节数组 - 优化版本
    let promise = blob.array_buffer();
    let array_buffer = wasm_bindgen_futures::JsFuture::from(promise).await?
        .dyn_into::<js_sys::ArrayBuffer>()?;
    
    let uint8_array = Uint8Array::new(&array_buffer);
    let length = uint8_array.length() as usize;
    
    // 预分配正确大小的Vec，避免重新分配
    let mut result = Vec::with_capacity(length);
    result.resize(length, 0);
    
    // 使用更高效的方式复制数据
    uint8_array.copy_to(&mut result);
    
    log_performance(&format!("成功提取帧，PNG数据长度: {} bytes", result.len()));
    
    Ok(result)
}

// 将ImageData转换为PNG格式的字节数组
#[wasm_bindgen]
pub async fn image_data_to_png(image_data: &ImageData) -> Result<Vec<u8>, JsValue> {
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()?;
    
    // 设置canvas尺寸
    canvas.set_width(image_data.width());
    canvas.set_height(image_data.height());
    
    // 获取2D渲染上下文
    let context = canvas
        .get_context("2d")?
        .unwrap()
        .dyn_into::<CanvasRenderingContext2d>()?;
    
    // 将ImageData绘制到canvas上
    let _ = context.put_image_data(image_data, 0.0, 0.0);
    
    // 将canvas转换为blob
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let canvas_clone = canvas.clone();
        let resolve_clone = resolve.clone();
        
        let callback = Closure::wrap(Box::new(move |blob: web_sys::Blob| {
            resolve_clone.call1(&JsValue::UNDEFINED, &blob).unwrap();
        }) as Box<dyn FnMut(web_sys::Blob)>);
        
        canvas_clone.to_blob(callback.as_ref().unchecked_ref()).unwrap();
        callback.forget();
    });
    
    let blob = wasm_bindgen_futures::JsFuture::from(promise).await?
        .dyn_into::<Blob>()?;
    
    // 将blob转换为字节数组 - 优化版本
    let promise = blob.array_buffer();
    let array_buffer = wasm_bindgen_futures::JsFuture::from(promise).await?
        .dyn_into::<js_sys::ArrayBuffer>()?;
    
    let uint8_array = Uint8Array::new(&array_buffer);
    let length = uint8_array.length() as usize;
    
    // 预分配正确大小的Vec，避免重新分配
    let mut result = Vec::with_capacity(length);
    result.resize(length, 0);
    
    // 使用更高效的方式复制数据
    uint8_array.copy_to(&mut result);
    
    Ok(result)
}

// 完整的视频文件处理函数
#[wasm_bindgen]
pub async fn process_video_file(file: &File) -> Result<Vec<u8>, JsValue> {
    console::log_1(&format!("开始处理视频文件: {}", file.name()).into());
    
    // 创建视频元素
    let video = create_video_element_from_file(file).await?;
    
    console::log_1(&format!("创建视频元素完成").into());

    // 设置视频到第一帧
    video.set_current_time(0.0);
    
    // 等待一小段时间确保视频准备好
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let timeout = Closure::wrap(Box::new(move || {
            resolve.call0(&JsValue::UNDEFINED).unwrap();
        }) as Box<dyn FnMut()>);
        
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                timeout.as_ref().unchecked_ref(),
                100 // 等待100毫秒
            ).unwrap();
        
        timeout.forget();
    });
    
    wasm_bindgen_futures::JsFuture::from(promise).await?;
    
    // 提取第一帧
    let frame_data = extract_first_frame_from_video(&video).await?;
    
    // 清理对象URL
    let url = video.src();
    let _ = web_sys::Url::revoke_object_url(&url);
    
    console::log_1(&"视频文件处理完成".into());
    Ok(frame_data)
}
