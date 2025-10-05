import * as cdk from 'aws-cdk-lib';
import * as iam from 'aws-cdk-lib/aws-iam';
import * as lambda from 'aws-cdk-lib/aws-lambda';
import * as logs from 'aws-cdk-lib/aws-logs';
import { Construct } from 'constructs';
import { retrieveConfig } from './config';
import path from 'path';

const config = retrieveConfig();

const LAMBDA_IMAGE_PATH = path.join(__dirname, '../../app/target/lambda/lambda/bootstrap.zip');

export class CdkStack extends cdk.Stack {
  constructor(scope: Construct, id: string, props?: cdk.StackProps) {
    super(scope, id, props);

    const logGroup = new logs.LogGroup(
      this,
      `${config.serviceName}-lambda-log-group`,
      {
        logGroupName: `/aws/lambda/${config.serviceName}`,
        retention: logs.RetentionDays.TWO_WEEKS,
        removalPolicy: cdk.RemovalPolicy.DESTROY,
      },
    );

    const role = new iam.Role(
      this,
      `${config.serviceName}-lambda-role`,
      {
        roleName: `${config.serviceName}-lambda`,
        assumedBy: new iam.ServicePrincipal('lambda.amazonaws.com'),
        description: `${config.serviceName} lambda's role`,
      },
    );

    // Default policy for logging
    role.attachInlinePolicy(
      new iam.Policy(
        this,
        `${config.serviceName}-lambda-default-policy`,
        {
          policyName: `${config.serviceName}-lambda-default-policy`,
          statements: [new iam.PolicyStatement({
            effect: iam.Effect.ALLOW,
            actions: [
              'logs:CreateLogStream',
              'logs:PutLogEvents',
            ],
            resources: [logGroup.logGroupArn],
          })],
        },
      ),
    );

    const lmd = new lambda.Function(
      this,
      `${config.serviceName}-lambda`,
      {
        functionName: `${config.serviceName}`,
        runtime: lambda.Runtime.PROVIDED_AL2023,
        handler: 'bootstrap',
        architecture: lambda.Architecture.ARM_64,
        code: lambda.Code.fromAsset(LAMBDA_IMAGE_PATH),
        logGroup,
        role,
        memorySize: 128,
        timeout: cdk.Duration.seconds(30),
        environment: {
          SLACK_TOKEN: '',
          SIGNING_SECRET: '',
        },
        retryAttempts: 0,
      },
    );

    lmd.addFunctionUrl({
      authType: lambda.FunctionUrlAuthType.NONE,
      cors: {
        allowedOrigins: ['*'],
        allowedMethods: [lambda.HttpMethod.POST],
        allowedHeaders: ['*'],
      },
    });
  }
}
