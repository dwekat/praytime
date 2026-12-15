use super::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

const SAMPLE: &str = r#"{
"times":{"Imsak":"05:20","Fajr":"05:30","Sunrise":"06:45","Dhuhr":"12:10",
"Asr":"15:20","Sunset":"17:30","Maghrib":"17:30","Isha":"19:00",
"Midnight":"23:30","Firstthird":"21:30","Lastthird":"01:30"},
"meta":{"latitude":25.2048,"longitude":55.2708,"timezone":"Asia/Dubai",
"method":{"id":8,"name":"Gulf","params":{"Fajr":19.5,"Isha":"90 min"}},
"latitudeAdjustmentMethod":"ANGLE_BASED","midnightMode":"STANDARD","school":"STANDARD","offset":{}}
}"#;

async fn exchange(
    status: u16,
    headers: &str,
    body: &str,
) -> (Result<TimesResponse, Error>, String) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1/times", listener.local_addr().unwrap());
    let server = async {
        let (socket, _) = listener.accept().await.unwrap();
        let mut stream = BufReader::new(socket);
        let mut request = String::new();
        for _ in 0..32 {
            if stream.read_line(&mut request).await.unwrap() == 2 {
                break;
            }
        }
        let response =
            format!("HTTP/1.1 {status} Test\r\n{headers}Connection: close\r\n\r\n{body}");
        stream
            .get_mut()
            .write_all(response.as_bytes())
            .await
            .unwrap();
        request
    };
    let client = Client::new("secret").unwrap();
    let request = client
        .times()
        .latitude(25.2048)
        .longitude(55.2708)
        .date("2026-12-11")
        .timezone("Asia/Dubai")
        .method("GULF")
        .school("HANAFI")
        .latitude_adjustment("ONE_SEVENTH")
        .midnight_mode("JAFARI")
        .shafaq("general")
        .format("24h");
    tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(request.send_to(&url), server)
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn wire_contract() {
    let (result, request) = exchange(200, "", SAMPLE).await;
    let response = result.unwrap();
    assert_eq!(response.times.fajr.to_string(), "05:30");
    assert_eq!(response.meta.method.id, 8);
    assert!(request.starts_with("GET /v1/times?latitude=25.2048&longitude=55.2708&date=2026-12-11&timezone=Asia%2FDubai&method=GULF&school=HANAFI&latitudeAdjustment=ONE_SEVENTH&midnightMode=JAFARI&format=24h&shafaq=general HTTP/1.1\r\n"));
    assert!(request.contains("\r\nauthorization: Bearer secret\r\n"));
    assert_eq!(request.matches("secret").count(), 1);
}

#[tokio::test]
async fn status_and_body_errors() {
    let error = exchange(400, "", r#"{"error":{"date":["invalid"]}}"#)
        .await
        .0
        .unwrap_err();
    assert!(matches!(error, Error::Api{status:400,fields,..} if fields["date"]==["invalid"]));
    for status in [429, 503] {
        let error = exchange(status, "Retry-After: 60\r\n", "busy")
            .await
            .0
            .unwrap_err();
        assert!(matches!(error,Error::Api{status:s,retry_after:Some(60),..} if s==status));
    }
    assert!(matches!(
        exchange(302, "Location: /elsewhere\r\n", "").await.0,
        Err(Error::Api { status: 302, .. })
    ));
    assert!(matches!(
        exchange(200, "", "{}").await.0,
        Err(Error::Decode(_))
    ));
    assert!(matches!(
        exchange(200, "", &"x".repeat(MAX_BODY + 1)).await.0,
        Err(Error::TooLarge)
    ));
}

#[tokio::test]
async fn invalid_inputs() {
    for key in ["", " ", "bad key", "key\r\nX: bad"] {
        assert!(matches!(Client::new(key), Err(Error::InvalidKey)));
    }
    assert!(matches!(
        Client::new("key").unwrap().times().send().await,
        Err(Error::InvalidQuery)
    ));
}

#[tokio::test]
async fn numeric_times_and_unauthorized() {
    let sample = SAMPLE.replace("\"05:30\"", "5.5");
    let result = exchange(200, "", &sample).await.0.unwrap();
    assert!(matches!(result.times.fajr, TimeValue::Number(5.5)));
    let err = exchange(401, "", r#"{"message":"denied"}"#)
        .await
        .0
        .unwrap_err();
    assert!(matches!(err,Error::Api{status:401,message:Some(m),..} if m=="denied"));
}
